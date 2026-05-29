use std::collections::HashSet;

use chrono::{Datelike, Duration, NaiveDate, Weekday};

use crate::types::TimeEntry;

#[derive(Debug, Clone, PartialEq)]
pub struct DailyTotal {
    pub date: NaiveDate,
    pub hours: f32,
}

pub fn hours_for_date(entries: &[TimeEntry], date: NaiveDate) -> f32 {
    entries
        .iter()
        .filter(|entry| entry.date == date)
        .map(TimeEntry::hours)
        .sum()
}

pub fn hours_for_range(entries: &[TimeEntry], start: NaiveDate, end: NaiveDate) -> f32 {
    entries
        .iter()
        .filter(|entry| entry.date >= start && entry.date <= end)
        .map(TimeEntry::hours)
        .sum()
}

pub fn daily_totals(entries: &[TimeEntry], start: NaiveDate, end: NaiveDate) -> Vec<DailyTotal> {
    let mut totals = Vec::new();
    let mut current = start;
    while current <= end {
        totals.push(DailyTotal {
            date: current,
            hours: hours_for_date(entries, current),
        });
        current += Duration::days(1);
    }
    totals
}

pub fn is_weekend(date: NaiveDate) -> bool {
    matches!(date.weekday(), Weekday::Sat | Weekday::Sun)
}

pub fn target_hours_for_workdays(
    start: NaiveDate,
    end: NaiveDate,
    holidays: &HashSet<NaiveDate>,
    daily_target: f32,
) -> f32 {
    let mut workdays = 0;
    let mut current = start;
    while current <= end {
        if !is_weekend(current) && !holidays.contains(&current) {
            workdays += 1;
        }
        current += Duration::days(1);
    }
    workdays as f32 * daily_target
}
