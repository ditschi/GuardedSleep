//! The stable ids of the tones.

/// Stable, stored ids. The string form is persisted by the platforms: never rename one.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AlarmToneId {
    Classic,
    Low,
    Beacon,
    Rising,
    Chime,
}

impl AlarmToneId {
    /// The default tone: today's sound, and the fallback for any unknown stored value.
    pub const DEFAULT: AlarmToneId = AlarmToneId::Classic;

    /// Picker order (design §3).
    pub const ALL: [AlarmToneId; 5] = [
        AlarmToneId::Classic,
        AlarmToneId::Low,
        AlarmToneId::Beacon,
        AlarmToneId::Rising,
        AlarmToneId::Chime,
    ];

    pub const fn as_str(self) -> &'static str {
        match self {
            AlarmToneId::Classic => "classic",
            AlarmToneId::Low => "low",
            AlarmToneId::Beacon => "beacon",
            AlarmToneId::Rising => "rising",
            AlarmToneId::Chime => "chime",
        }
    }

    pub fn parse(id: &str) -> Option<AlarmToneId> {
        AlarmToneId::ALL.into_iter().find(|t| t.as_str() == id)
    }
}
