use chrono::NaiveDate;

use crate::error::{NoTimeError, Result};
use crate::types::{TimeEntry, TimeEntryItem, TimeEntryRequest};

pub fn build_create_request(
    existing_entries: &[TimeEntry],
    date: NaiveDate,
    task_id: i64,
    hours: f32,
    notes: Option<String>,
) -> Result<TimeEntryRequest> {
    validate_hours(hours)?;
    let mut entries = entries_for_slot(existing_entries, date, task_id)
        .into_iter()
        .map(entry_to_item)
        .collect::<Vec<_>>();
    entries.push(TimeEntryItem {
        description: notes.unwrap_or_default(),
        duration: hours_to_seconds(hours),
    });
    Ok(TimeEntryRequest {
        entries,
        task_id,
        date,
    })
}

pub fn build_update_request(
    existing_entries: &[TimeEntry],
    entry_id: i64,
    hours: Option<f32>,
    notes: Option<String>,
) -> Result<TimeEntryRequest> {
    if let Some(hours) = hours {
        validate_hours(hours)?;
    }
    let target = existing_entries
        .iter()
        .find(|entry| entry.id == Some(entry_id))
        .ok_or_else(|| NoTimeError::Validation(format!("entry {entry_id} not found")))?;

    let entries = entries_for_slot(existing_entries, target.date, target.task_id)
        .into_iter()
        .map(|entry| {
            if entry.id == Some(entry_id) {
                TimeEntryItem {
                    description: notes
                        .clone()
                        .unwrap_or_else(|| entry.notes.clone().unwrap_or_default()),
                    duration: hours.map_or(entry.duration_s, hours_to_seconds),
                }
            } else {
                entry_to_item(entry)
            }
        })
        .collect();

    Ok(TimeEntryRequest {
        entries,
        task_id: target.task_id,
        date: target.date,
    })
}

pub fn requires_notes(
    existing_entries: &[TimeEntry],
    date: NaiveDate,
    task_id: i64,
    editing_id: Option<i64>,
) -> bool {
    if editing_id.is_some() {
        return false;
    }
    existing_entries
        .iter()
        .any(|entry| entry.date == date && entry.task_id == task_id)
}

fn entries_for_slot(
    existing_entries: &[TimeEntry],
    date: NaiveDate,
    task_id: i64,
) -> Vec<&TimeEntry> {
    let mut entries = existing_entries
        .iter()
        .filter(|entry| entry.date == date && entry.task_id == task_id)
        .collect::<Vec<_>>();
    entries.sort_by_key(|entry| entry.id);
    entries
}

fn entry_to_item(entry: &TimeEntry) -> TimeEntryItem {
    TimeEntryItem {
        description: entry.notes.clone().unwrap_or_default(),
        duration: entry.duration_s,
    }
}

fn validate_hours(hours: f32) -> Result<()> {
    if hours.is_finite() && hours > 0.0 {
        Ok(())
    } else {
        Err(NoTimeError::Validation(
            "hours must be greater than zero".to_string(),
        ))
    }
}

fn hours_to_seconds(hours: f32) -> i64 {
    (hours * 3600.0).round() as i64
}
