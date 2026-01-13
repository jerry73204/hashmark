use std::fmt::Display;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum TreeHashError {
    #[error("Serialization error: {0}")]
    SerializationError(String),

    #[error("Path resolution failed for '{path}': {reason}")]
    PathResolution { path: String, reason: String },

    #[error("Reflect access failed for '{path}': {reason}")]
    ReflectAccess { path: String, reason: String },
}

impl serde::ser::Error for TreeHashError {
    fn custom<T: Display>(msg: T) -> Self {
        TreeHashError::SerializationError(msg.to_string())
    }
}
