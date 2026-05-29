pub type Result<T> = std::result::Result<T, NoTimeError>;

#[derive(Debug, thiserror::Error)]
pub enum NoTimeError {
    #[error("authentication failed")]
    AuthFailed,
    #[error("token expired")]
    TokenExpired,
    #[error("validation failed: {0}")]
    Validation(String),
    #[error("server error: {0}")]
    Server(String),
    #[error("assistant error: {0}")]
    Assistant(String),
    #[error(transparent)]
    Http(#[from] reqwest::Error),
    #[error(transparent)]
    Date(#[from] chrono::ParseError),
    #[error(transparent)]
    Json(#[from] serde_json::Error),
}
