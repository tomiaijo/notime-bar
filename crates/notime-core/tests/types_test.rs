use chrono::NaiveDate;
use notime_core::{TimeEntry, TimeEntryItem, TimeEntryRequest, UserProps};
use serde_json::json;

#[test]
fn time_entry_hours_converts_seconds_to_decimal_hours() -> Result<(), Box<dyn std::error::Error>> {
    let entry = TimeEntry {
        duration_s: 5400,
        ..TimeEntry::default()
    };
    assert_eq!(entry.hours(), 1.5);
    Ok(())
}

#[test]
fn user_props_balance_hours_converts_seconds_to_hours() -> Result<(), Box<dyn std::error::Error>> {
    let props = UserProps {
        id: 1,
        show_balance: true,
        balance: -5400,
        locked_date: NaiveDate::parse_from_str("2026-05-01", "%Y-%m-%d")?,
        show_payroll: false,
    };
    assert_eq!(props.balance_hours(), -1.5);
    assert_eq!(props.balance_formatted(), "-1:30");
    Ok(())
}

#[test]
fn time_entry_request_serializes_with_camel_case() -> Result<(), Box<dyn std::error::Error>> {
    let request = TimeEntryRequest {
        entries: vec![TimeEntryItem {
            description: "Planning".to_string(),
            duration: 7200,
        }],
        task_id: 42,
        date: NaiveDate::parse_from_str("2026-05-29", "%Y-%m-%d")?,
    };

    let value = serde_json::to_value(request)?;
    assert_eq!(
        value,
        json!({
            "entries": [{"description": "Planning", "duration": 7200}],
            "taskId": 42,
            "date": "2026-05-29"
        })
    );
    Ok(())
}
