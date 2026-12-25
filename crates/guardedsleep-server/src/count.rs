//! The count line of an ended day (change `count-active-pairings`, design D3).

use guardedsleep_core::output::civil_date;
use guardedsleep_relay::DayTotal;

/// The line the operator reads: a date, a number and, for a day not counted in full, a marker.
pub(crate) fn line(total: &DayTotal) -> String {
    let marker = if total.incomplete { " incomplete" } else { "" };
    format!(
        "{} active_pairings={}{marker}",
        civil_date(total.day.0),
        total.count
    )
}

#[cfg(test)]
mod tests {
    use guardedsleep_relay::UtcDay;

    use super::*;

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
