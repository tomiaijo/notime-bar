use chrono::NaiveDate;
use reqwest::{Client, StatusCode};

use crate::error::{NoTimeError, Result};
use crate::types::{
    Account, LoginRequest, LoginResponse, OrganizationSettings, Task, TaskProject, TaskWrapper,
    TimeEntry, TimeEntryRequest, UserProps,
};

#[derive(Clone)]
pub struct NoTimeClient {
    client: Client,
    endpoint: String,
    token: Option<String>,
}

impl NoTimeClient {
    pub fn new(endpoint: impl Into<String>, token: Option<String>) -> Self {
        Self {
            client: Client::new(),
            endpoint: endpoint.into().trim_end_matches('/').to_string(),
            token,
        }
    }

    pub fn set_token(&mut self, token: String) {
        self.token = Some(token);
    }

    pub async fn login(&self, username: &str, password: &str) -> Result<String> {
        let url = format!("{}/api/authenticate", self.endpoint);
        let response = self
            .client
            .post(url)
            .json(&LoginRequest {
                username: username.to_string(),
                password: password.to_string(),
                remember_me: true,
            })
            .send()
            .await?;
        match response.status() {
            StatusCode::OK => {
                let body: LoginResponse = response.json().await?;
                Ok(body.id_token)
            }
            StatusCode::UNAUTHORIZED => Err(NoTimeError::AuthFailed),
            status => Err(NoTimeError::Server(format!("login failed: {status}"))),
        }
    }

    pub async fn account(&self) -> Result<Account> {
        self.get_json("/api/account").await
    }

    pub async fn user_props(&self) -> Result<UserProps> {
        self.get_json("/api/user-props").await
    }

    pub async fn organization_settings(&self) -> Result<OrganizationSettings> {
        self.get_json("/api/organization-settings").await
    }

    pub async fn tasks(&self, end_date: NaiveDate) -> Result<Vec<(Task, Option<TaskProject>)>> {
        let wrappers: Vec<TaskWrapper> = self
            .get_json(&format!("/api/query/alltasks?end={end_date}"))
            .await?;
        Ok(wrappers
            .into_iter()
            .map(|wrapper| (wrapper.task, wrapper.project))
            .collect())
    }

    pub async fn time_entries(&self, start: NaiveDate, end: NaiveDate) -> Result<Vec<TimeEntry>> {
        self.get_json(&format!("/api/time-entries?start={start}&end={end}"))
            .await
    }

    pub async fn holidays(&self, start: NaiveDate, end: NaiveDate) -> Result<Vec<NaiveDate>> {
        self.get_json(&format!("/api/query/holidays?start={start}&end={end}"))
            .await
    }

    pub async fn save_entries(&self, request: &TimeEntryRequest) -> Result<Vec<TimeEntry>> {
        let response = self
            .authorized(
                self.client
                    .post(format!("{}/api/time-entries", self.endpoint)),
            )
            .json(request)
            .send()
            .await?;
        match response.status() {
            StatusCode::OK | StatusCode::CREATED => Ok(response.json().await?),
            StatusCode::UNAUTHORIZED => Err(NoTimeError::TokenExpired),
            status => Err(NoTimeError::Server(format!(
                "failed to save entries: {status}"
            ))),
        }
    }

    pub async fn delete_entry(&self, id: i64) -> Result<()> {
        let response = self
            .authorized(
                self.client
                    .delete(format!("{}/api/time-entries/{id}", self.endpoint)),
            )
            .send()
            .await?;
        match response.status() {
            StatusCode::OK | StatusCode::NO_CONTENT => Ok(()),
            StatusCode::UNAUTHORIZED => Err(NoTimeError::TokenExpired),
            status => Err(NoTimeError::Server(format!(
                "failed to delete entry: {status}"
            ))),
        }
    }

    async fn get_json<T: serde::de::DeserializeOwned>(&self, path: &str) -> Result<T> {
        let response = self
            .authorized(self.client.get(format!("{}{}", self.endpoint, path)))
            .send()
            .await?;
        match response.status() {
            StatusCode::OK => Ok(response.json().await?),
            StatusCode::UNAUTHORIZED => Err(NoTimeError::TokenExpired),
            status => Err(NoTimeError::Server(format!("request failed: {status}"))),
        }
    }

    fn authorized(&self, request: reqwest::RequestBuilder) -> reqwest::RequestBuilder {
        if let Some(token) = &self.token {
            request.bearer_auth(token)
        } else {
            request
        }
    }
}
