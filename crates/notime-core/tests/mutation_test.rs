use chrono::NaiveDate;
use notime_core::mutation::{build_create_request, build_update_request, requires_notes};
use notime_core::{NoTimeError, TimeEntry};

#[test]
fn create_first_entry_builds_single_item_request() -> Result<(), Box<dyn std::error::Error>> {
    let date = NaiveDate::parse_from_str("2026-05-29", "%Y-%m-%d")?;
    let request = build_create_request(&[], date, 10, 2.0, Some("Planning".to_string()))?;

    assert_eq!(request.date, date);
    assert_eq!(request.task_id, 10);
    assert_eq!(request.entries.len(), 1);
    assert_eq!(request.entries[0].description, "Planning");
    assert_eq!(request.entries[0].duration, 7200);
    Ok(())
}

#[test]
fn create_second_entry_preserves_existing_slot_entries() -> Result<(), Box<dyn std::error::Error>> {
    let date = NaiveDate::parse_from_str("2026-05-29", "%Y-%m-%d")?;
    let existing = vec![TimeEntry {
        id: Some(1),
        date,
        task_id: 10,
        duration_s: 3600,
        notes: Some("Existing".to_string()),
        ..TimeEntry::default()
    }];

    let request = build_create_request(&existing, date, 10, 2.0, Some("New".to_string()))?;

    assert_eq!(request.entries.len(), 2);
    assert_eq!(request.entries[0].description, "Existing");
    assert_eq!(request.entries[0].duration, 3600);
    assert_eq!(request.entries[1].description, "New");
    assert_eq!(request.entries[1].duration, 7200);
    assert!(requires_notes(&existing, date, 10, None));
    Ok(())
}

#[test]
fn update_one_entry_preserves_siblings() -> Result<(), Box<dyn std::error::Error>> {
    let date = NaiveDate::parse_from_str("2026-05-29", "%Y-%m-%d")?;
    let existing = vec![
        TimeEntry {
            id: Some(1),
            date,
            task_id: 10,
            duration_s: 3600,
            notes: Some("First".to_string()),
            ..TimeEntry::default()
        },
        TimeEntry {
            id: Some(2),
            date,
            task_id: 10,
            duration_s: 7200,
            notes: Some("Second".to_string()),
            ..TimeEntry::default()
        },
    ];

    let request = build_update_request(&existing, 2, Some(1.5), Some("Changed".to_string()))?;

    assert_eq!(request.entries.len(), 2);
    assert_eq!(request.entries[0].description, "First");
    assert_eq!(request.entries[0].duration, 3600);
    assert_eq!(request.entries[1].description, "Changed");
    assert_eq!(request.entries[1].duration, 5400);
    Ok(())
}

#[test]
fn invalid_hours_return_validation_errors() -> Result<(), Box<dyn std::error::Error>> {
    let date = NaiveDate::parse_from_str("2026-05-29", "%Y-%m-%d")?;
    let result = build_create_request(&[], date, 10, 0.0, None);
    assert!(matches!(result, Err(NoTimeError::Validation(_))));
    Ok(())
}

#[test]
fn missing_update_entry_returns_validation_error() -> Result<(), Box<dyn std::error::Error>> {
    let result = build_update_request(&[], 99, Some(1.0), None);
    assert!(matches!(result, Err(NoTimeError::Validation(_))));
    Ok(())
}
