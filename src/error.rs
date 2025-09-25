//! Error types for bafishka fs operations

use std::path::PathBuf;
use thiserror::Error;

#[derive(Error, Debug)]
pub enum BafishkaError {
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),

    #[error("Path not found: {path}")]
    PathNotFound { path: PathBuf },

    #[error("Permission denied: {path}")]
    PermissionDenied { path: PathBuf },

    #[error("Invalid path: {path}")]
    InvalidPath { path: PathBuf },

    #[error("Glob pattern error: {pattern}")]
    GlobPattern { pattern: String },

    #[error("Regex error: {0}")]
    Regex(#[from] regex::Error),

    #[error("JSON serialization error: {0}")]
    Json(#[from] serde_json::Error),

    #[error("General error: {message}")]
    General { message: String },

    #[error("Expression evaluation error: {0}")]
    EvaluationError(String),

    #[error("Parse error: {0}")]
    ParseError(String),

    #[error("Operation failed: {0}")]
    OperationFailed(String),
}

pub type BafishkaResult<T> = Result<T, BafishkaError>;