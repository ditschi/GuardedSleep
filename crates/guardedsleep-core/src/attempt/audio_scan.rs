//! The audio m-lines of an SDP, reduced to their directions.

/// Direction of an audio m-line as the peer wrote it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Dir {
    SendOnly,
    RecvOnly,
    SendRecv,
    Inactive,
}

/// One `m=audio` section of an SDP, reduced to what the direction rule needs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct AudioLine {
    /// Own direction attribute, else the session-level one; `None` when there is neither or the
    /// section contradicts itself (anything ambiguous fails).
    pub(super) dir: Option<Dir>,
    /// Port 0: the line was rejected, which counts as `inactive`.
    pub(super) rejected: bool,
}

impl AudioLine {
    pub(super) fn effective(self) -> Option<Dir> {
        if self.rejected {
            Some(Dir::Inactive)
        } else {
            self.dir
        }
    }

    /// Exactly this direction on a line that was not rejected.
    pub(super) fn is(self, dir: Dir) -> bool {
        !self.rejected && self.dir == Some(dir)
    }
}

fn direction_attribute(line: &str) -> Option<Dir> {
    match line {
        "a=sendonly" => Some(Dir::SendOnly),
        "a=recvonly" => Some(Dir::RecvOnly),
        "a=sendrecv" => Some(Dir::SendRecv),
        "a=inactive" => Some(Dir::Inactive),
        _ => None,
    }
}

/// An `m=audio` section while its attributes are being read.
struct OpenSection {
    rejected: bool,
    dir: Option<Dir>,
    conflicting: bool,
}

impl OpenSection {
    /// A second, different direction attribute makes the section ambiguous.
    fn note_direction(&mut self, dir: Dir) {
        if self.dir.is_some_and(|d| d != dir) {
            self.conflicting = true;
        }
        self.dir = Some(dir);
    }

    fn close(self, session_dir: Option<Dir>) -> AudioLine {
        let dir = if self.conflicting {
            None
        } else {
            self.dir.or(session_dir)
        };
        AudioLine {
            dir,
            rejected: self.rejected,
        }
    }
}

/// A line-by-line reader of an SDP that collects its audio sections.
#[derive(Default)]
struct AudioScan {
    session_dir: Option<Dir>,
    in_media: bool,
    open: Option<OpenSection>,
    lines: Vec<AudioLine>,
}

impl AudioScan {
    fn read_line(&mut self, line: &str) {
        if let Some(rest) = line.strip_prefix("m=") {
            self.start_media(rest);
        } else if let Some(dir) = direction_attribute(line) {
            self.note_direction(dir);
        }
    }

    /// An `m=` line closes the section before it; only audio opens a new one.
    fn start_media(&mut self, rest: &str) {
        self.close_open();
        self.in_media = true;
        if let Some(fields) = rest.strip_prefix("audio ") {
            let rejected = fields.split(' ').next() == Some("0");
            self.open = Some(OpenSection {
                rejected,
                dir: None,
                conflicting: false,
            });
        }
    }

    fn note_direction(&mut self, dir: Dir) {
        if !self.in_media {
            self.session_dir = Some(dir);
        } else if let Some(section) = self.open.as_mut() {
            section.note_direction(dir);
        }
    }

    fn close_open(&mut self) {
        if let Some(section) = self.open.take() {
            self.lines.push(section.close(self.session_dir));
        }
    }

    fn finish(mut self) -> Vec<AudioLine> {
        self.close_open();
        self.lines
    }
}

/// The audio m-lines of `sdp` in order. A section's direction is its own `a=` attribute, or the
/// session-level one when it has none. Other media (video, application) are not our concern.
pub(super) fn audio_lines(sdp: &str) -> Vec<AudioLine> {
    let mut scan = AudioScan::default();
    for raw in sdp.split('\n') {
        scan.read_line(raw.trim_end_matches('\r'));
    }
    scan.finish()
}
