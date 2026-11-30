//! Calendar dates for `last_vetted`: parsing, Unix seconds and the staleness rule.

/// A calendar date; ordering is chronological.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Date {
    pub year: i32,
    pub month: u32,
    pub day: u32,
}

fn is_leap_year(year: i32) -> bool {
    year % 4 == 0 && (year % 100 != 0 || year % 400 == 0)
}

fn days_in_month(year: i32, month: u32) -> Option<u32> {
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => Some(31),
        4 | 6 | 9 | 11 => Some(30),
        2 if is_leap_year(year) => Some(29),
        2 => Some(28),
        _ => None,
    }
}

impl Date {
    /// `YYYY-MM-DD`, a real calendar day.
    pub fn parse(text: &str) -> Option<Self> {
        let parts: Vec<&str> = text.split('-').collect();
        let [y, m, d] = parts[..] else {
            return None;
        };
        let fixed_width = [(y, 4), (m, 2), (d, 2)]
            .iter()
            .all(|(field, width)| field.len() == *width);
        if !fixed_width {
            return None;
        }
        let date = Self {
            year: y.parse().ok()?,
            month: m.parse().ok()?,
            day: d.parse().ok()?,
        };
        let days = days_in_month(date.year, date.month)?;
        (1..=days).contains(&date.day).then_some(date)
    }

    /// The date from Unix seconds (civil-from-days, proleptic Gregorian).
    pub fn from_unix_seconds(secs: u64) -> Self {
        let z = (secs / 86_400) as i64 + 719_468;
        let era = z.div_euclid(146_097);
        let doe = z.rem_euclid(146_097);
        let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
        let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
        let mp = (5 * doy + 2) / 153;
        let day = (doy - (153 * mp + 2) / 5 + 1) as u32;
        let month = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
        let year = (yoe + era * 400) as i32 + i32::from(month <= 2);
        Self { year, month, day }
    }

    /// True when `self` is more than `months` months before `today`.
    pub fn older_than_months(self, months: i32, today: Date) -> bool {
        let total = self.year * 12 + self.month as i32 - 1 + months;
        let limit = Date {
            year: total.div_euclid(12),
            month: total.rem_euclid(12) as u32 + 1,
            day: self.day,
        };
        limit < today
    }
}
