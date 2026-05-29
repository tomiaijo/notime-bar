use std::collections::HashSet;

use chrono::NaiveDate;
use notime_core::summary::{
    daily_totals, hours_for_date, hours_for_range, is_weekend, target_hours_for_workdays,
};
use notime_core::TimeEntry;

#[test]
fn totals_include_multiple_entries_per_day() -> Result<(), Box<dyn std::error::Error>> {
    let monday = NaiveDate::parse_from_str("2026-05-25", "%Y-%m-%d")?;
    let tuesday = NaiveDate::parse_from_str("2026-05-26", "%Y-%m-%d")?;
    let entries = vec![
        TimeEntry::new(monday, 1, 2.0, None),
        TimeEntry::new(monday, 2, 1.5, None),
        TimeEntry::new(tuesday, 1, 3.0, None),
    ];

    assert_eq!(hours_for_date(&entries, monday), 3.5);
    assert_eq!(hours_for_range(&entries, monday, tuesday), 6.5);

    let totals = daily_totals(&entries, monday, tuesday);
    assert_eq!(totals.len(), 2);
    assert_eq!(totals[0].hours, 3.5);
    assert_eq!(totals[1].hours, 3.0);
    Ok(())
}

#[test]
fn target_hours_skip_weekends_and_holidays() -> Result<(), Box<dyn std::error::Error>> {
    let monday = NaiveDate::parse_from_str("2026-05-25", "%Y-%m-%d")?;
    let sunday = NaiveDate::parse_from_str("2026-05-31", "%Y-%m-%d")?;
    let wednesday = NaiveDate::parse_from_str("2026-05-27", "%Y-%m-%d")?;
    let saturday = NaiveDate::parse_from_str("2026-05-30", "%Y-%m-%d")?;
    let holidays = HashSet::from([wednesday]);

    assert!(is_weekend(saturday));
    assert_eq!(
        target_hours_for_workdays(monday, sunday, &holidays, 7.5),
        30.0
    );
    Ok(())
}
