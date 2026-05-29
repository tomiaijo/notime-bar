use chrono::NaiveDate;
use serde::Deserialize;
use serde_json::{json, Value};

use crate::error::{NoTimeError, Result};
use crate::types::{Project, TimeEntry};

#[derive(Debug, Clone, PartialEq)]
pub struct AssistantConfig {
    pub base_url: String,
    pub api_key: String,
    pub model: String,
    pub send_names: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct AssistantRequestContext {
    pub today: NaiveDate,
    pub selected_date: NaiveDate,
    pub week_start: NaiveDate,
    pub week_end: NaiveDate,
    pub projects: Vec<Project>,
    pub entries: Vec<TimeEntry>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum AssistantAction {
    CreateEntry {
        date: NaiveDate,
        task_id: i64,
        hours: f32,
        notes: Option<String>,
    },
    UpdateEntry {
        entry_id: i64,
        hours: Option<f32>,
        notes: Option<String>,
    },
    DeleteEntry {
        entry_id: i64,
    },
    QueryResult {
        message: String,
    },
    ClarifyTask {
        prompt: String,
        task_ids: Vec<i64>,
    },
}

#[derive(Debug, Clone, PartialEq)]
pub struct AssistantReply {
    pub message: String,
    pub actions: Vec<AssistantAction>,
}

#[derive(Default, Clone)]
pub struct OpenAiCompatibleAssistantClient {
    http: reqwest::Client,
}

impl OpenAiCompatibleAssistantClient {
    pub fn new() -> Self {
        Self {
            http: reqwest::Client::new(),
        }
    }

    pub async fn send_message(
        &self,
        config: &AssistantConfig,
        context: &AssistantRequestContext,
        user_message: &str,
    ) -> Result<AssistantReply> {
        let url = format!(
            "{}/v1/chat/completions",
            config.base_url.trim_end_matches('/')
        );
        let body = json!({
            "model": config.model,
            "messages": [
                {
                    "role": "system",
                    "content": build_system_prompt(context, config.send_names)?
                },
                {
                    "role": "user",
                    "content": user_message
                }
            ],
            "tools": tool_schema(),
            "tool_choice": "auto"
        });

        let response = self
            .http
            .post(url)
            .bearer_auth(&config.api_key)
            .json(&body)
            .send()
            .await?;

        if !response.status().is_success() {
            return Err(NoTimeError::Assistant(format!(
                "chat request failed: {}",
                response.status()
            )));
        }

        parse_chat_response(response.json::<ChatCompletionResponse>().await?)
    }
}

pub fn build_system_prompt(context: &AssistantRequestContext, send_names: bool) -> Result<String> {
    let projects = if send_names {
        serde_json::to_value(&context.projects)?
    } else {
        anonymized_projects(&context.projects)
    };
    let entries = context
        .entries
        .iter()
        .map(|entry| {
            json!({
                "id": entry.id,
                "date": entry.date,
                "hours": entry.hours(),
                "task_id": entry.task_id,
                "notes": entry.notes,
            })
        })
        .collect::<Vec<_>>();

    Ok(format!(
        r#"You are a time tracking assistant for NoTime.

Return structured tool calls for every requested mutation or query. Never claim that an entry was saved unless the app confirms it after your tool call.

Today: {today}
Selected date: {selected_date}
Current week: {week_start} to {week_end}

Projects and tasks:
{projects}

Recent entries:
{entries}

Rules:
- Use create_entry to propose new time entries.
- Use update_entry to propose changes to existing entries.
- Use delete_entry to propose deletions.
- Use query_result to answer questions about visible entries.
- Use clarify_task if a task or project is ambiguous.
- Dates must use YYYY-MM-DD.
- Hours must be decimal hours.
"#,
        today = context.today,
        selected_date = context.selected_date,
        week_start = context.week_start,
        week_end = context.week_end,
        projects = serde_json::to_string_pretty(&projects)?,
        entries = serde_json::to_string_pretty(&entries)?
    ))
}

pub fn tool_schema() -> Value {
    json!([
        {
            "type": "function",
            "function": {
                "name": "create_entry",
                "description": "Propose a new time entry.",
                "parameters": {
                    "type": "object",
                    "properties": {
                        "date": {"type": "string", "description": "YYYY-MM-DD"},
                        "task_id": {"type": "integer"},
                        "hours": {"type": "number"},
                        "notes": {"type": "string"}
                    },
                    "required": ["date", "task_id", "hours"]
                }
            }
        },
        {
            "type": "function",
            "function": {
                "name": "update_entry",
                "description": "Propose updating an existing entry.",
                "parameters": {
                    "type": "object",
                    "properties": {
                        "entry_id": {"type": "integer"},
                        "hours": {"type": "number"},
                        "notes": {"type": "string"}
                    },
                    "required": ["entry_id"]
                }
            }
        },
        {
            "type": "function",
            "function": {
                "name": "delete_entry",
                "description": "Propose deleting an entry.",
                "parameters": {
                    "type": "object",
                    "properties": {
                        "entry_id": {"type": "integer"}
                    },
                    "required": ["entry_id"]
                }
            }
        },
        {
            "type": "function",
            "function": {
                "name": "query_result",
                "description": "Answer a question about visible time tracking data.",
                "parameters": {
                    "type": "object",
                    "properties": {
                        "message": {"type": "string"}
                    },
                    "required": ["message"]
                }
            }
        },
        {
            "type": "function",
            "function": {
                "name": "clarify_task",
                "description": "Ask the user to choose from candidate task IDs.",
                "parameters": {
                    "type": "object",
                    "properties": {
                        "prompt": {"type": "string"},
                        "task_ids": {
                            "type": "array",
                            "items": {"type": "integer"}
                        }
                    },
                    "required": ["prompt", "task_ids"]
                }
            }
        }
    ])
}

fn anonymized_projects(projects: &[Project]) -> Value {
    Value::Array(
        projects
            .iter()
            .enumerate()
            .map(|(project_index, project)| {
                let tasks = project
                    .tasks
                    .iter()
                    .enumerate()
                    .map(|(task_index, task)| {
                        json!({
                            "id": task.id,
                            "name": format!("Task {}", task_index + 1),
                            "disabled": task.disabled,
                            "projectId": task.project_id,
                        })
                    })
                    .collect::<Vec<_>>();
                json!({
                    "id": project.id,
                    "name": format!("Project {}", project_index + 1),
                    "tasks": tasks,
                })
            })
            .collect(),
    )
}

fn parse_chat_response(response: ChatCompletionResponse) -> Result<AssistantReply> {
    let choice = response
        .choices
        .into_iter()
        .next()
        .ok_or_else(|| NoTimeError::Assistant("chat response had no choices".to_string()))?;
    let message_text = choice.message.content.unwrap_or_default();
    let mut actions = Vec::new();

    for tool_call in choice.message.tool_calls.unwrap_or_default() {
        actions.push(action_from_tool_call(tool_call)?);
    }

    if actions.is_empty() && !message_text.trim().is_empty() {
        actions.push(AssistantAction::QueryResult {
            message: message_text.clone(),
        });
    }

    Ok(AssistantReply {
        message: message_text,
        actions,
    })
}

fn action_from_tool_call(tool_call: ToolCall) -> Result<AssistantAction> {
    match tool_call.function.name.as_str() {
        "create_entry" => {
            let args: CreateEntryArgs = serde_json::from_str(&tool_call.function.arguments)?;
            Ok(AssistantAction::CreateEntry {
                date: NaiveDate::parse_from_str(&args.date, "%Y-%m-%d")?,
                task_id: args.task_id,
                hours: args.hours as f32,
                notes: args.notes,
            })
        }
        "update_entry" => {
            let args: UpdateEntryArgs = serde_json::from_str(&tool_call.function.arguments)?;
            Ok(AssistantAction::UpdateEntry {
                entry_id: args.entry_id,
                hours: args.hours.map(|hours| hours as f32),
                notes: args.notes,
            })
        }
        "delete_entry" => {
            let args: DeleteEntryArgs = serde_json::from_str(&tool_call.function.arguments)?;
            Ok(AssistantAction::DeleteEntry {
                entry_id: args.entry_id,
            })
        }
        "query_result" => {
            let args: QueryResultArgs = serde_json::from_str(&tool_call.function.arguments)?;
            Ok(AssistantAction::QueryResult {
                message: args.message,
            })
        }
        "clarify_task" => {
            let args: ClarifyTaskArgs = serde_json::from_str(&tool_call.function.arguments)?;
            Ok(AssistantAction::ClarifyTask {
                prompt: args.prompt,
                task_ids: args.task_ids,
            })
        }
        name => Err(NoTimeError::Assistant(format!(
            "unknown assistant tool call: {name}"
        ))),
    }
}

#[derive(Debug, Deserialize)]
struct ChatCompletionResponse {
    choices: Vec<ChatChoice>,
}

#[derive(Debug, Deserialize)]
struct ChatChoice {
    message: ChatMessage,
}

#[derive(Debug, Deserialize)]
struct ChatMessage {
    content: Option<String>,
    tool_calls: Option<Vec<ToolCall>>,
}

#[derive(Debug, Deserialize)]
struct ToolCall {
    function: ToolFunction,
}

#[derive(Debug, Deserialize)]
struct ToolFunction {
    name: String,
    arguments: String,
}

#[derive(Debug, Deserialize)]
struct CreateEntryArgs {
    date: String,
    task_id: i64,
    hours: f64,
    notes: Option<String>,
}

#[derive(Debug, Deserialize)]
struct UpdateEntryArgs {
    entry_id: i64,
    hours: Option<f64>,
    notes: Option<String>,
}

#[derive(Debug, Deserialize)]
struct DeleteEntryArgs {
    entry_id: i64,
}

#[derive(Debug, Deserialize)]
struct QueryResultArgs {
    message: String,
}

#[derive(Debug, Deserialize)]
struct ClarifyTaskArgs {
    prompt: String,
    task_ids: Vec<i64>,
}
