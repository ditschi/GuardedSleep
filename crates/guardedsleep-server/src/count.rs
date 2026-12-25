//! The count line of an ended day (change `count-active-pairings`, design D3).

use guardedsleep_relay::{DayTotal, UtcDay};

/// `YYYY-MM-DD` of a UTC day, so that no date library is needed for one line a day.
pub(crate) fn date(day: UtcDay) -> String {
    // The civil-from-days algorithm: it counts from 1 March of year 0 in eras of 400 years, which
    // puts the leap day at the end of each year.
    // https://howardhinnant.github.io/date_algorithms.html#civil_from_days
    let z = day.0.saturating_add(719_468);
    let era = z / 146_097;
    let doe = z % 146_097;
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = era * 400 + yoe + u64::from(m <= 2);
    format!("{y:04}-{m:02}-{d:02}")
}

/// The line the operator reads: a date, a number and, for a day not counted in full, a marker.
pub(crate) fn line(total: &DayTotal) -> String {
    let marker = if total.incomplete { " incomplete" } else { "" };
    format!(
        "{} active_pairings={}{marker}",
        date(total.day),
        total.count
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_day_number_is_written_as_a_calendar_date() {
        let days = [0, 11_016, 20_828, 47_541];
        assert_eq!(
            days.map(|n| date(UtcDay(n))),
            ["1970-01-01", "2000-02-29", "2027-01-10", "2100-03-01"]
        );
    }

    #[test]
    fn a_day_not_counted_in_full_carries_the_marker() {
        let total = |incomplete| DayTotal {
            day: UtcDay(20_828),
            count: 12,
            incomplete,
        };
        assert_eq!(line(&total(false)), "2027-01-10 active_pairings=12");
        assert_eq!(
            line(&total(true)),
            "2027-01-10 active_pairings=12 incomplete"
        );
    }
}
