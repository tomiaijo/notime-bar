use chrono::NaiveDate;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LoginRequest {
    pub username: String,
    pub password: String,
    pub remember_me: bool,
}

#[derive(Debug, Clone, Deserialize)]
pub struct LoginResponse {
    pub id_token: String,
}

#[derive(Debug, Clone, Deserialize, PartialEq)]
pub struct Account {
    pub id: i64,
    pub login: String,
    #[serde(rename = "firstName")]
    pub first_name: String,
    #[serde(rename = "lastName")]
    pub last_name: String,
    #[serde(rename = "imageUrl")]
    pub image_url: Option<String>,
    pub activated: bool,
    #[serde(rename = "langKey")]
    pub lang_key: String,
    pub authorities: Vec<String>,
    pub organizations: Vec<Organization>,
    #[serde(rename = "featureFlags")]
    pub feature_flags: Vec<String>,
}

#[derive(Debug, Clone, Deserialize, PartialEq)]
pub struct Organization {
    pub id: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct UserProps {
    pub id: i64,
    #[serde(rename = "showBalance")]
    pub show_balance: bool,
    pub balance: i64,
    #[serde(rename = "lockedDate")]
    pub locked_date: NaiveDate,
    #[serde(rename = "showPayroll")]
    pub show_payroll: bool,
}

impl UserProps {
    pub fn balance_hours(&self) -> f32 {
        self.balance as f32 / 3600.0
    }

    pub fn balance_formatted(&self) -> String {
        let total_minutes = (self.balance.abs() / 60) as i32;
        let hours = total_minutes / 60;
        let minutes = total_minutes % 60;
        let sign = if self.balance >= 0 { "+" } else { "-" };
        format!("{sign}{hours}:{minutes:02}")
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Task {
    pub id: i64,
    pub name: String,
    pub disabled: bool,
    #[serde(rename = "projectId")]
    pub project_id: i64,
    pub rate: Option<f64>,
    #[serde(rename = "balancePercent")]
    pub balance_percent: i32,
    pub description: Option<String>,
}

#[derive(Debug, Clone, Deserialize, PartialEq)]
pub struct TaskProject {
    pub id: i64,
    pub name: String,
}

#[derive(Debug, Clone, Deserialize, PartialEq)]
pub struct TaskWrapper {
    pub task: Task,
    pub project: Option<TaskProject>,
}

#[derive(Debug, Clone, Default, Deserialize, Serialize, PartialEq)]
pub struct TimeEntry {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<i64>,
    #[serde(default)]
    pub date: NaiveDate,
    #[serde(rename = "durationS")]
    #[serde(default)]
    pub duration_s: i64,
    #[serde(default)]
    pub notes: Option<String>,
    #[serde(default)]
    pub rate: Option<f64>,
    #[serde(rename = "userId", skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    pub user_id: Option<i64>,
    #[serde(rename = "taskId")]
    #[serde(default)]
    pub task_id: i64,
}

impl TimeEntry {
    pub fn hours(&self) -> f32 {
        self.duration_s as f32 / 3600.0
    }

    pub fn new(date: NaiveDate, task_id: i64, hours: f32, notes: Option<String>) -> Self {
        Self {
            id: None,
            date,
            duration_s: (hours * 3600.0).round() as i64,
            notes,
            rate: None,
            user_id: None,
            task_id,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct TimeEntryItem {
    pub description: String,
    pub duration: i64,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct TimeEntryRequest {
    pub entries: Vec<TimeEntryItem>,
    pub task_id: i64,
    pub date: NaiveDate,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Project {
    pub id: i64,
    pub name: String,
    pub tasks: Vec<Task>,
}

#[derive(Debug, Clone, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct OrganizationSettings {
    pub id: i64,
    pub default_workday_length_s: i64,
}

impl OrganizationSettings {
    pub fn default_workday_hours(&self) -> f32 {
        self.default_workday_length_s as f32 / 3600.0
    }
}
