//! Driving a `Link`: feeding it inputs, recording the trace and performing the actions it returns
//! on the fake platform.

use super::*;

/// The wall clock, like a tick, says nothing about activity.
pub(super) fn is_tick_input(input: &LinkInput) -> bool {
    matches!(input, LinkInput::Tick | LinkInput::WallClock { .. })
}

impl World {
    pub(super) fn deliver(&mut self, a: ActorIx, input: LinkInput) {
        if !self.actors[a].alive {
            return;
        }
        let now = self.now;
        if !is_tick_input(&input) {
            self.actors[a].last_input_at = now;
        }
        if let Some((h, id)) = self.actors[a].hub {
            self.deliver_hub(a, h, id, input);
            return;
        }
        self.start_recording(a);
        let recorded = self.actors[a].rec.map(|_| input.clone());
        self.log_input(a, &input);
        let Some(link) = self.actors[a].link.as_mut() else {
            return;
        };
        let actions = link.handle(now, input);
        self.log_actions(a, &actions);
        self.record_step(a, recorded, &actions);
        self.exec(a, actions);
    }

    /// Feeds a hub link's input to its hub. Hub-wide inputs (start, tick, levels, settings) reach
    /// the hub once, through its first link; the others stay with their link.
    fn deliver_hub(&mut self, a: ActorIx, h: usize, id: LinkId, input: LinkInput) {
        let input = HubInput::from_link(id, input);
        if id != LinkId(0) && !matches!(input, HubInput::Link { .. }) {
            return;
        }
        self.deliver_hub_input(h, a, input);
    }

    /// Feeds a hub input to hub `h`; `a` is the actor that asked.
    pub(super) fn deliver_hub_input(&mut self, h: usize, a: ActorIx, input: HubInput) {
        let now = self.now;
        let Some(slot) = self.hubs.get_mut(h) else {
            return;
        };
        let actions = slot.hub.handle(now, input);
        let first = slot.members.first().copied().unwrap_or(a);
        let mut answers = Vec::new();
        for action in actions {
            match action {
                HubAction::Link { link, action } => {
                    let member = self
                        .hubs
                        .get(h)
                        .and_then(|s| s.members.get(usize::from(link.0)).copied());
                    if let Some(m) = member {
                        self.exec_one(m, action);
                    }
                }
                HubAction::Emit {
                    event: HubEvent::InviteNeeded { by },
                } => {
                    self.record_json(first, hub_event_json(&HubEvent::InviteNeeded { by }));
                    answers.extend(self.open_invite_input(h, by));
                }
                HubAction::Emit {
                    event: HubEvent::InviteOpened { link },
                } => {
                    self.record_json(first, hub_event_json(&HubEvent::InviteOpened { link }));
                    self.seat_invite_actor(h, link);
                }
                HubAction::SetMic { link, enabled } => self.record_json(
                    first,
                    json!({"type": "hub_set_mic", "link": link.0, "enabled": enabled}),
                ),
                HubAction::Emit { event } => self.record_json(first, hub_event_json(&event)),
            }
        }
        for input in answers {
            self.deliver_hub_input(h, a, input);
        }
    }

    /// The platform's answer to `HubEvent::InviteNeeded`: the config of the scenario's invite
    /// peer and a fixed invite text (the real codec is the platform's, tested elsewhere).
    fn open_invite_input(&self, h: usize, by: LinkId) -> Option<HubInput> {
        let ix = self.actors.iter().position(|a| a.invite_hub == Some(h))?;
        Some(HubInput::OpenInvite {
            by,
            config: self.actors[ix].cfg.clone(),
            invite: InviteText("sim-invite".to_owned()),
        })
    }

    /// The invite peer becomes the member behind the hub's pending link.
    fn seat_invite_actor(&mut self, h: usize, link: LinkId) {
        let Some(ix) = self.actors.iter().position(|a| a.invite_hub == Some(h)) else {
            return;
        };
        self.actors[ix].hub = Some((h, link));
        if let Some(slot) = self.hubs.get_mut(h) {
            if usize::from(link.0) == slot.members.len() {
                slot.members.push(ActorIx::from(ix));
            }
        }
    }

    /// A recorded event that is not a `LinkEvent` (the hub's).
    fn record_json(&mut self, a: ActorIx, ev: Value) {
        let t = self.now;
        self.actors[a].events.push(EvRec {
            t,
            ev,
            since_contact: 0,
        });
    }

    /// The first input of a live `Link` opens its trace record.
    fn start_recording(&mut self, a: ActorIx) {
        if !self.should_record(a) {
            return;
        }
        let ac = &self.actors[a];
        self.recs.push(TraceRec::new(
            RecId {
                actor: &ac.name,
                instance: ac.instance,
            },
            ac.cfg.clone(),
        ));
        self.actors[a].rec = Some(self.recs.len() - 1);
    }

    fn should_record(&self, a: ActorIx) -> bool {
        let ac = &self.actors[a];
        self.record && ac.rec.is_none() && ac.link.is_some()
    }

    fn record_step(&mut self, a: ActorIx, input: Option<LinkInput>, actions: &[LinkAction]) {
        if let (Some(r), Some(input)) = (self.actors[a].rec, input) {
            self.recs[r].push(
                RecordedStep {
                    now: self.now,
                    input,
                },
                actions,
            );
        }
    }

    pub(super) fn exec(&mut self, a: ActorIx, actions: Vec<LinkAction>) {
        for act in actions {
            self.exec_one(a, act);
        }
    }

    /// Sorts one action into the part of the fake platform that performs it. Every variant is
    /// named, so a new core action does not compile until it is placed.
    fn exec_one(&mut self, a: ActorIx, act: LinkAction) {
        match act {
            LinkAction::Emit { event } => self.record_event(a, event),
            LinkAction::OpenMailbox { .. }
            | LinkAction::CloseMailbox { .. }
            | LinkAction::MailboxSend { .. } => self.exec_mailbox(a, act),
            LinkAction::CreateAttempt { .. }
            | LinkAction::CloseAttempt { .. }
            | LinkAction::CreateOffer { .. }
            | LinkAction::CreateAnswer { .. }
            | LinkAction::SetRemoteDescription { .. }
            | LinkAction::SendData { .. } => self.exec_attempt(a, act),
            LinkAction::PlayTalkChime { .. } | LinkAction::SetTalkMic { .. } => {
                self.exec_talk(a, act)
            }
            LinkAction::SetPlaybackDucked { .. }
            | LinkAction::SetTalkPlayback { .. }
            | LinkAction::AddIceCandidate { .. }
            | LinkAction::SetMicEnabled { .. }
            | LinkAction::ProbeTone { .. }
            | LinkAction::MeasureAmbient { .. }
            | LinkAction::ApplyQuiet
            | LinkAction::Output { .. } => {}
            LinkAction::PersistConnected => {
                self.record_json(a, json!({"type": "persist_connected"}))
            }
            LinkAction::ClearResume => self.record_json(a, json!({"type": "clear_resume"})),
        }
    }

    fn exec_mailbox(&mut self, a: ActorIx, act: LinkAction) {
        match act {
            LinkAction::OpenMailbox { id, kind, url } => {
                let relay = self.relay_of(kind, id, &url);
                self.connect(a, id, relay);
            }
            LinkAction::CloseMailbox { id } => self.close_mailbox(a, id),
            LinkAction::MailboxSend { id, frame } => self.client_send_on(a, id, frame, None),
            _ => {}
        }
    }

    fn close_mailbox(&mut self, a: ActorIx, id: MailboxId) {
        let Some(s) = self.actors[a].socks.remove(&id) else {
            return;
        };
        self.close_toward_server(a, SockIx::from(s));
    }

    fn exec_attempt(&mut self, a: ActorIx, act: LinkAction) {
        match act {
            LinkAction::CreateAttempt {
                attempt,
                ice_servers,
                ..
            } => self.create_attempt(PcRef::new(a, attempt.into()), ice_servers),
            LinkAction::CloseAttempt { attempt } => {
                self.record_json(a, json!({"type": "close_attempt"}));
                self.close_attempt(a, attempt.into());
            }
            LinkAction::CreateOffer { attempt } => {
                self.schedule_local_desc(PcRef::new(a, attempt.into()), SdpKind::Offer);
            }
            LinkAction::CreateAnswer { attempt } => {
                self.schedule_local_desc(PcRef::new(a, attempt.into()), SdpKind::Answer);
            }
            LinkAction::SetRemoteDescription { attempt, sdp, .. } => {
                self.set_remote(a, attempt, &sdp);
            }
            LinkAction::SendData { attempt, text } => self.send_data(a, attempt, text),
            _ => {}
        }
    }

    fn create_attempt(&mut self, pc: PcRef, ice_servers: Vec<IceServer>) {
        let a = pc.actor;
        self.attempts.push((a.index(), self.now));
        self.attempt_ice.push((a.index(), self.now, ice_servers));
        if self.actors[a].has_open_pc() {
            self.violations.push(format!(
                "{}: create_attempt {} while another attempt is live",
                self.actors[a].name,
                pc.handle.raw()
            ));
        }
        self.new_pc(a, pc.handle);
    }

    fn schedule_local_desc(&mut self, pc: PcRef, kind: SdpKind) {
        let d = self.rng.range(5, 30);
        self.push(self.now + d, 2, PeerEv::LocalDesc { pc, kind });
    }

    /// The fake platform of talk-back: a healthy one. The chime takes 600 ms, the microphone
    /// attaches 30 ms after it was asked to; what the baby's microphone hears (`levels`,
    /// `talk_levels` verbs) is up to the scenario.
    fn exec_talk(&mut self, a: ActorIx, act: LinkAction) {
        match act {
            LinkAction::PlayTalkChime { attempt, .. } => {
                self.push_input(a, 600, LinkInput::TalkChimeDone { attempt });
            }
            LinkAction::SetTalkMic { enabled: true, .. } => {
                self.push_input(a, 30, LinkInput::TalkMicAttached);
            }
            _ => {}
        }
    }

    /// Feeds `input` to actor `a` after `delay` ms.
    pub(super) fn push_input(&mut self, a: ActorIx, delay: u64, input: LinkInput) {
        self.push(self.now + delay, 2, ActorEv::Input { actor: a, input });
    }

    pub(super) fn record_event(&mut self, a: ActorIx, event: LinkEvent) {
        let now = self.now;
        let ac = &mut self.actors[a];
        if let LinkEvent::Status { status } = &event {
            ac.statuses.push((now, status.clone()));
        }
        // Like a platform: persist the pinned parent secret, so that a restarted process
        // (`restart_process`) is configured with it.
        if let LinkEvent::ParentPinned {
            secret,
            window_until_s,
        } = &event
        {
            ac.cfg.pinned_parent = Some(secret.clone());
            ac.cfg.pin_window_until_s = *window_until_s;
        }
        let since = if ac.last_rx_data == 0 {
            now
        } else {
            now.saturating_sub(ac.last_rx_data)
        };
        ac.events.push(EvRec {
            t: now,
            ev: serde_json::to_value(&event).unwrap_or(Value::Null),
            since_contact: since,
        });
    }

    pub(crate) fn schedule_raw_tick(&mut self, actor: impl Into<ActorIx>, delay: u64) {
        let actor = actor.into();
        self.push(self.now + delay, 3, ActorEv::RawTick { actor });
    }

    pub(crate) fn schedule_raw_act(&mut self, actor: impl Into<ActorIx>, delay: u64) {
        let actor = actor.into();
        self.push(self.now + delay, 3, ActorEv::RawAct { actor });
    }

    pub(crate) fn add_raw_actor(&mut self, name: &str, role: Role, raw: RawState) -> usize {
        let seed = link_seed(self.seed, name, 0);
        let cfg = LinkConfig::with_defaults(role, encode_psk(&synthetic_psk("A")), &seed);
        let room = raw.room.clone();
        let mut a = Actor::new(name, role, cfg, room);
        a.raw = Some(raw);
        self.actors.push(a);
        self.actors.len() - 1
    }
}

/// The trace record of a hub event.
fn hub_event_json(event: &HubEvent) -> Value {
    match event {
        HubEvent::Status { status } => json!({"type": "hub_status", "status": {
            "connected": status.connected, "total": status.total,
            "link_states": status.links.iter()
                .map(|l| (l.link.0.to_string(), json!(l.state)))
                .collect::<serde_json::Map<String, Value>>()}}),
        HubEvent::LinkReleased { link, .. } => json!({"type": "hub_link_released", "link": link.0}),
        HubEvent::LinkForgotten { link } => json!({"type": "hub_link_forgotten", "link": link.0}),
        HubEvent::ParentRemoved { link } => json!({"type": "hub_parent_removed", "link": link.0}),
        HubEvent::TombstoneKept { link, .. } => {
            json!({"type": "hub_tombstone_kept", "link": link.0})
        }
        HubEvent::TombstoneEnded { link, reason } => {
            json!({"type": "hub_tombstone_ended", "link": link.0, "reason": reason})
        }
        HubEvent::ForgetRefused { link } => json!({"type": "hub_forget_refused", "link": link.0}),
        HubEvent::InviteNeeded { by } => json!({"type": "hub_invite_needed", "by": by.0}),
        HubEvent::InviteOpened { link } => json!({"type": "hub_invite_opened", "link": link.0}),
        HubEvent::InviteEnded { link, added } => {
            json!({"type": "hub_invite_ended", "link": link.0, "added": added})
        }
        HubEvent::Resume { links } => json!({"type": "hub_resume", "links": links.iter()
            .map(|r| json!({"in_grace": r.in_grace, "trusted_in_session": r.trusted_in_session}))
            .collect::<Vec<Value>>()}),
    }
}
