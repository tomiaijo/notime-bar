use chrono::NaiveDate;
use notime_core::assistant::{
    build_system_prompt, AssistantAction, AssistantConfig, AssistantRequestContext,
    OpenAiCompatibleAssistantClient,
};
use notime_core::{Project, Task, TimeEntry};
use serde_json::json;
use wiremock::matchers::{body_partial_json, header, method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

fn task(id: i64, project_id: i64, name: &str) -> Task {
    Task {
        id,
        name: name.to_string(),
        disabled: false,
        project_id,
        rate: None,
        balance_percent: 100,
        description: None,
    }
}

fn context() -> Result<AssistantRequestContext, Box<dyn std::error::Error>> {
    let today = NaiveDate::parse_from_str("2026-05-29", "%Y-%m-%d")?;
    Ok(AssistantRequestContext {
        today,
        selected_date: today,
        week_start: NaiveDate::parse_from_str("2026-05-25", "%Y-%m-%d")?,
        week_end: NaiveDate::parse_from_str("2026-05-31", "%Y-%m-%d")?,
        projects: vec![Project {
            id: 7,
            name: "NoTimeBar".to_string(),
            tasks: vec![task(42, 7, "Planning")],
        }],
        entries: vec![TimeEntry {
            id: Some(100),
            date: today,
            task_id: 42,
            duration_s: 3600,
            notes: Some("Existing".to_string()),
            ..TimeEntry::default()
        }],
    })
}

#[test]
fn prompt_includes_dates_entries_and_names_when_allowed() -> Result<(), Box<dyn std::error::Error>>
{
    let prompt = build_system_prompt(&context()?, true)?;

    assert!(prompt.contains("Today: 2026-05-29"));
    assert!(prompt.contains("NoTimeBar"));
    assert!(prompt.contains("Planning"));
    assert!(prompt.contains("\"id\": 100"));
    Ok(())
}

#[test]
fn prompt_anonymized_mode_excludes_project_and_task_names() -> Result<(), Box<dyn std::error::Error>>
{
    let prompt = build_system_prompt(&context()?, false)?;

    assert!(!prompt.contains("NoTimeBar"));
    assert!(!prompt.contains("Planning"));
    assert!(prompt.contains("Project 1"));
    assert!(prompt.contains("Task 1"));
    Ok(())
}

#[tokio::test]
async fn assistant_request_sends_bearer_auth_model_and_maps_create_tool(
) -> Result<(), Box<dyn std::error::Error>> {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/v1/chat/completions"))
        .and(header("authorization", "Bearer chat-key"))
        .and(body_partial_json(json!({
            "model": "gpt-test",
            "tool_choice": "auto"
        })))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "choices": [{
                "message": {
                    "content": "Create 2h for Planning today?",
                    "tool_calls": [{
                        "function": {
                            "name": "create_entry",
                            "arguments": "{\"date\":\"2026-05-29\",\"task_id\":42,\"hours\":2,\"notes\":\"Planning\"}"
                        }
                    }]
                }
            }]
        })))
        .mount(&server)
        .await;

    let client = OpenAiCompatibleAssistantClient::new();
    let reply = client
        .send_message(
            &AssistantConfig {
                base_url: server.uri(),
                api_key: "chat-key".to_string(),
                model: "gpt-test".to_string(),
                send_names: true,
            },
            &context()?,
            "log 2h planning today",
        )
        .await?;

    assert_eq!(reply.message, "Create 2h for Planning today?");
    assert_eq!(
        reply.actions,
        vec![AssistantAction::CreateEntry {
            date: NaiveDate::parse_from_str("2026-05-29", "%Y-%m-%d")?,
            task_id: 42,
            hours: 2.0,
            notes: Some("Planning".to_string())
        }]
    );
    Ok(())
}

#[tokio::test]
async fn plain_answer_maps_to_query_result_without_local_parsing(
) -> Result<(), Box<dyn std::error::Error>> {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/v1/chat/completions"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "choices": [{
                "message": {
                    "content": "Today you logged 1h.",
                    "tool_calls": []
                }
            }]
        })))
        .mount(&server)
        .await;

    let client = OpenAiCompatibleAssistantClient::new();
    let reply = client
        .send_message(
            &AssistantConfig {
                base_url: server.uri(),
                api_key: "chat-key".to_string(),
                model: "gpt-test".to_string(),
                send_names: true,
            },
            &context()?,
            "2h planning today",
        )
        .await?;

    assert_eq!(
        reply.actions,
        vec![AssistantAction::QueryResult {
            message: "Today you logged 1h.".to_string()
        }]
    );
    Ok(())
}
