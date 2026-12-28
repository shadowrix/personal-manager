use thiserror::Error;

#[derive(Debug, Error)]
pub enum Error {
    #[error("{0}")]
    Validation(String),
    #[error("task not found: {0}")]
    TaskNotFound(String),
    #[error("invalid markdown in {path}: {message}")]
    InvalidMarkdown { path: String, message: String },
    #[error("no active task")]
    NoActiveTask,
    #[error("no running timer")]
    NotRunning,
    #[error("time entries must not overlap")]
    Overlap,
    #[error("vault lock poisoned")]
    Poisoned,
    #[error(transparent)]
    Io(#[from] std::io::Error),
    #[error(transparent)]
    Yaml(#[from] serde_yaml_ng::Error),
    #[error(transparent)]
    Json(#[from] serde_json::Error),
}

pub type Result<T> = std::result::Result<T, Error>;

impl Error {
    pub fn validation(message: impl Into<String>) -> Self {
        Self::Validation(message.into())
    }
}
