//! The device name a unit sends its peer, cleaned for display on the other unit.

use serde::{Deserialize, Serialize};

/// Longest device name the baby shows, in characters.
pub const MAX_DEVICE_NAME_CHARS: usize = 64;

/// A device name as the baby may show it: control (Cc), format (Cf, which includes zero-width and
/// bidirectional override characters) and line and paragraph separator (Zl, Zp) characters removed,
/// trimmed, at most [`MAX_DEVICE_NAME_CHARS`] characters.
pub fn clean_device_name(raw: &str) -> String {
    let cleaned: String = raw.chars().filter(|c| !is_unwanted_in_name(*c)).collect();
    cleaned.trim().chars().take(MAX_DEVICE_NAME_CHARS).collect()
}

/// Unicode general categories Cc, Cf, Zl and Zp. `char` has no category lookup in `std`, so the
/// Cf and separator code points are listed (Unicode 16; new Cf characters are rare).
fn is_unwanted_in_name(c: char) -> bool {
    if c.is_control() {
        return true;
    }
    matches!(
        u32::from(c),
        0x00AD
            | 0x0600..=0x0605
            | 0x061C
            | 0x06DD
            | 0x070F
            | 0x0890..=0x0891
            | 0x08E2
            | 0x180E
            | 0x200B..=0x200F
            | 0x2028..=0x202E
            | 0x2060..=0x2064
            | 0x2066..=0x206F
            | 0xFEFF
            | 0xFFF9..=0xFFFB
            | 0x110BD
            | 0x110CD
            | 0x13430..=0x1343F
            | 0x1BCA0..=0x1BCA3
            | 0x1D173..=0x1D17A
            | 0xE0001
            | 0xE0020..=0xE007F
    )
}

/// A peer's device name as an event carries it. Its `Debug` prints only the length: the name is
/// display data that must reach no log, so a `{:?}` of an event never shows it (`pairing`,
/// "Baby device name"). On the wire and in JSON it is the plain string.
#[derive(Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct DeviceName(pub String);

impl DeviceName {
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl From<String> for DeviceName {
    fn from(name: String) -> Self {
        Self(name)
    }
}

impl std::fmt::Debug for DeviceName {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "DeviceName(<{} chars>)", self.0.chars().count())
    }
}

#[cfg(test)]
mod tests {
    use super::DeviceName;

    #[test]
    fn debug_shows_the_length_and_never_the_name() {
        let shown = format!("{:?}", DeviceName("Nursery".into()));
        assert_eq!(shown, "DeviceName(<7 chars>)");
    }

    #[test]
    fn json_form_is_the_plain_string() {
        let v = serde_json::to_value(DeviceName("Nursery".into())).unwrap();
        assert_eq!(v, serde_json::json!("Nursery"));
        let back: DeviceName = serde_json::from_value(v).unwrap();
        assert_eq!(back.as_str(), "Nursery");
    }

    #[test]
    fn converts_from_a_string_without_changing_it() {
        assert_eq!(
            DeviceName::from("Leo's room".to_string()).as_str(),
            "Leo's room"
        );
        assert_eq!(DeviceName::from(String::new()).as_str(), "");
    }
}
