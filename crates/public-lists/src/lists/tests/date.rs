use super::*;

#[test]
fn dates() {
    assert_eq!(Date::parse("2024-02-29").map(|d| d.day), Some(29));
    assert_eq!(Date::parse("2025-02-29"), None);
    assert_eq!(Date::parse("2025-2-9"), None);
    assert_eq!(
        Date::from_unix_seconds(1_792_886_400),
        Date::parse("2026-10-25").unwrap()
    );
    assert_eq!(
        Date::from_unix_seconds(0),
        Date::parse("1970-01-01").unwrap()
    );
}
