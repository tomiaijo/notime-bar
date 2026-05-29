use chrono::NaiveDate;
use notime_core::client::NoTimeClient;
use notime_core::{NoTimeError, TimeEntryItem, TimeEntryRequest};
use serde_json::json;
use wiremock::matchers::{body_json, header, method, path, query_param};
use wiremock::{Mock, MockServer, ResponseTemplate};

#[tokio::test]
async fn login_success_returns_token() -> Result<(), Box<dyn std::error::Error>> {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/api/authenticate"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "id_token": "jwt-token"
        })))
        .mount(&server)
        .await;

    let client = NoTimeClient::new(server.uri(), None);
    let token = client.login("user", "pass").await?;

    assert_eq!(token, "jwt-token");
    Ok(())
}

#[tokio::test]
async fn login_unauthorized_returns_auth_failed() -> Result<(), Box<dyn std::error::Error>> {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/api/authenticate"))
        .respond_with(ResponseTemplate::new(401))
        .mount(&server)
        .await;

    let client = NoTimeClient::new(server.uri(), None);
    let result = client.login("user", "wrong").await;

    assert!(matches!(result, Err(NoTimeError::AuthFailed)));
    Ok(())
}

#[tokio::test]
async fn authenticated_get_sends_bearer_token() -> Result<(), Box<dyn std::error::Error>> {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/api/user-props"))
        .and(header("authorization", "Bearer jwt-token"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "id": 1,
            "showBalance": true,
            "balance": 3600,
            "lockedDate": "2026-05-01",
            "showPayroll": false
        })))
        .mount(&server)
        .await;

    let client = NoTimeClient::new(server.uri(), Some("jwt-token".to_string()));
    let props = client.user_props().await?;

    assert_eq!(props.balance_hours(), 1.0);
    Ok(())
}

#[tokio::test]
async fn time_entries_use_start_and_end_query_params() -> Result<(), Box<dyn std::error::Error>> {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/api/time-entries"))
        .and(query_param("start", "2026-05-25"))
        .and(query_param("end", "2026-05-31"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!([])))
        .mount(&server)
        .await;

    let client = NoTimeClient::new(server.uri(), None);
    let entries = client
        .time_entries(
            NaiveDate::parse_from_str("2026-05-25", "%Y-%m-%d")?,
            NaiveDate::parse_from_str("2026-05-31", "%Y-%m-%d")?,
        )
        .await?;

    assert!(entries.is_empty());
    Ok(())
}

#[tokio::test]
async fn save_entries_posts_exact_request_shape() -> Result<(), Box<dyn std::error::Error>> {
    let server = MockServer::start().await;
    let date = NaiveDate::parse_from_str("2026-05-29", "%Y-%m-%d")?;
    let request = TimeEntryRequest {
        entries: vec![TimeEntryItem {
            description: "Planning".to_string(),
            duration: 7200,
        }],
        task_id: 42,
        date,
    };

    Mock::given(method("POST"))
        .and(path("/api/time-entries"))
        .and(body_json(json!({
            "entries": [{"description": "Planning", "duration": 7200}],
            "taskId": 42,
            "date": "2026-05-29"
        })))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!([])))
        .mount(&server)
        .await;

    let client = NoTimeClient::new(server.uri(), None);
    let entries = client.save_entries(&request).await?;

    assert!(entries.is_empty());
    Ok(())
}

#[tokio::test]
async fn delete_entry_maps_no_content_to_success() -> Result<(), Box<dyn std::error::Error>> {
    let server = MockServer::start().await;
    Mock::given(method("DELETE"))
        .and(path("/api/time-entries/123"))
        .respond_with(ResponseTemplate::new(204))
        .mount(&server)
        .await;

    let client = NoTimeClient::new(server.uri(), None);
    client.delete_entry(123).await?;

    Ok(())
}
