//! Mirrors `arc.util.ArcRuntimeException`.

use std::fmt;

/// Unchecked exception counterpart of `arc.util.ArcRuntimeException`.
#[derive(Debug, Clone)]
pub struct ArcRuntimeException {
    pub message: String,
}

impl ArcRuntimeException {
    pub fn new(message: impl Into<String>) -> Self {
        ArcRuntimeException { message: message.into() }
    }
}

impl fmt::Display for ArcRuntimeException {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.message)
    }
}

impl std::error::Error for ArcRuntimeException {}
