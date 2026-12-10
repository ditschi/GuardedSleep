//! Runs the actions a `Link` returns against the fake signaling server and the fake WebRTC stack.

use guardedsleep_core::link::{LinkAction, LinkEvent, LinkState};

use super::{Pc, World};

impl World {
    pub(super) fn exec(&mut self, n: usize, actions: Vec<LinkAction>) {
        let (mut saw_output, mut saw_alert) = (false, false);
        for a in actions {
            match &a {
                LinkAction::Output { .. } => saw_output = true,
                LinkAction::Emit { .. } | LinkAction::ApplyQuiet => {
                    saw_alert = true;
                    if saw_output {
                        self.nodes[n].output_order_violations += 1;
                    }
                }
                _ => {}
            }
            self.exec_one(n, a);
        }
        if saw_output && saw_alert {
            self.nodes[n].batches_with_alert_and_output += 1;
        }
    }

    /// Routes each action to the stage that owns it. The match has no wildcard, so a new
    /// `LinkAction` variant fails to compile here until a stage handles it.
    fn exec_one(&mut self, n: usize, a: LinkAction) {
        match a {
            LinkAction::Output { event } => self.nodes[n].outputs.push(event),
            LinkAction::OpenMailbox { .. }
            | LinkAction::CloseMailbox { .. }
            | LinkAction::MailboxSend { .. } => self.exec_mailbox(n, a),
            LinkAction::CreateAttempt { .. }
            | LinkAction::CloseAttempt { .. }
            | LinkAction::CreateOffer { .. }
            | LinkAction::CreateAnswer { .. }
            | LinkAction::SetRemoteDescription { .. }
            | LinkAction::AddIceCandidate { .. }
            | LinkAction::SendData { .. } => self.exec_attempt(n, a),
            LinkAction::SetTalkMic { .. }
            | LinkAction::SetPlaybackDucked { .. }
            | LinkAction::PlayTalkChime { .. }
            | LinkAction::SetTalkPlayback { .. }
            | LinkAction::SetMicEnabled { .. }
            | LinkAction::ProbeTone { .. }
            | LinkAction::ApplyQuiet
            | LinkAction::MeasureAmbient { .. }
            | LinkAction::PersistConnected
            | LinkAction::ClearResume
            | LinkAction::Emit { .. } => self.exec_platform(n, a),
        }
    }

    fn exec_mailbox(&mut self, n: usize, a: LinkAction) {
        match a {
            // Only mailbox 0 has a fake server here; the others are logged for the test.
            LinkAction::OpenMailbox { id: 0, .. } => self.open_signaling(n),
            LinkAction::CloseMailbox { id: 0 } => self.close_signaling(n),
            LinkAction::MailboxSend { id: 0, frame } => self.node_to_server(n, &frame),
            other => self.nodes[n].other_mailbox_log.push((self.now, other)),
        }
    }

    fn exec_attempt(&mut self, n: usize, a: LinkAction) {
        if !matches!(a, LinkAction::SendData { .. }) {
            self.nodes[n].attempt_log.push((self.now, a.clone()));
        }
        match a {
            LinkAction::CreateAttempt { attempt, .. } => self.create_attempt(n, attempt),
            LinkAction::CloseAttempt { attempt } => {
                let at = self.now;
                let node = &mut self.nodes[n];
                node.talk_actions
                    .push((at, LinkAction::CloseAttempt { attempt }));
                self.close_attempt(n, attempt);
            }
            LinkAction::CreateOffer { attempt } => self.local_description(n, attempt, "offer"),
            LinkAction::CreateAnswer { attempt } => self.local_description(n, attempt, "answer"),
            LinkAction::SetRemoteDescription { attempt, sdp, .. } => {
                self.set_remote(n, attempt, &sdp);
            }
            LinkAction::SendData { attempt, text } => self.send_data_action(n, attempt, &text),
            // The fake stack has no ICE.
            _ => {}
        }
    }

    fn exec_platform(&mut self, n: usize, a: LinkAction) {
        match a {
            LinkAction::SetMicEnabled { enabled } => self.nodes[n].mic_calls.push(enabled),
            LinkAction::ProbeTone { hz, ms, rms } => self.nodes[n].probe_tones.push((hz, ms, rms)),
            LinkAction::ApplyQuiet => self.nodes[n].apply_quiet_calls += 1,
            LinkAction::Emit { event } => self.emit(n, event),
            // Like a platform: store the flag, so that a restarted run (`restart`) is configured
            // with it. `order` keeps the sequence for the tests.
            LinkAction::PersistConnected => {
                self.order.push(format!("persisted:{n}"));
                self.nodes[n].cfg.connected_since_start = true;
            }
            // Like a platform: forget the run, so that a restart never resumes it.
            LinkAction::ClearResume => {
                self.order.push(format!("cleared:{n}"));
                self.nodes[n].cfg.connected_since_start = false;
            }
            // The talk-back actions are recorded for the assertions.
            talk => self.nodes[n].talk_actions.push((self.now, talk)),
        }
    }

    fn create_attempt(&mut self, n: usize, attempt: u32) {
        assert!(
            self.nodes[n].pcs.values().all(|p| p.closed),
            "node {n}: create_attempt {attempt} while another attempt is live"
        );
        self.fp_seq += 1;
        let fp = format!("{:064x}", u64::from(self.fp_seq) * 7919 + 17);
        let node = &mut self.nodes[n];
        node.created.push(attempt);
        node.create_times.push(self.now);
        node.pcs.insert(attempt, Pc::new(fp));
    }

    fn send_data_action(&mut self, n: usize, attempt: u32, text: &str) {
        if text.contains("\"parent_pin\"") {
            self.order.push(format!("pin:{n}"));
        }
        self.send_data(n, attempt, text);
    }

    fn emit(&mut self, n: usize, event: LinkEvent) {
        if let LinkEvent::Status { status } = &event {
            let node = &mut self.nodes[n];
            node.max_level = node.max_level.max(status.level);
        }
        // Order marks for the first-connection tests: the connected state is marked once per entry.
        match &event {
            LinkEvent::ConnectedChime => self.order.push(format!("chime:{n}")),
            LinkEvent::Status { status } if status.state == LinkState::Connected => {
                let was = self.nodes[n].events.iter().rev().find_map(|e| match e {
                    LinkEvent::Status { status } => Some(status.state),
                    _ => None,
                });
                if was != Some(LinkState::Connected) {
                    self.order.push(format!("connected:{n}"));
                }
            }
            _ => {}
        }
        // Like a platform: persist the pinned parent secret, so that a restarted run (`restart`)
        // is configured with it.
        if let LinkEvent::ParentPinned {
            secret,
            window_until_s,
        } = &event
        {
            self.order.push(format!("pinned:{n}"));
            self.nodes[n].cfg.pinned_parent = Some(secret.clone());
            self.nodes[n].cfg.pin_window_until_s = *window_until_s;
        }
        self.nodes[n].events.push(event);
    }
}
