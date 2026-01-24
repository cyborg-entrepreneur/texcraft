//! WebSocket utilities for live reload
//!
//! This module provides WebSocket message types for the preview server.
//! These are used for future enhanced reload messages.

#![allow(dead_code)]

use serde::{Deserialize, Serialize};

/// Message types for WebSocket communication
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", content = "data")]
pub enum WsMessage {
    /// Reload the PDF
    Reload,
    /// Compilation error
    Error { message: String },
    /// Compilation warning
    Warning { message: String },
    /// Build started
    BuildStart,
    /// Build completed
    BuildComplete { duration_ms: u64 },
    /// Navigate to source location (synctex)
    SyncToSource {
        file: String,
        line: usize,
        column: usize,
    },
    /// Navigate to PDF location (synctex)
    SyncToPdf { page: usize, x: f64, y: f64 },
}

impl WsMessage {
    pub fn reload() -> String {
        "reload".to_string()
    }

    pub fn error(message: impl Into<String>) -> String {
        serde_json::to_string(&WsMessage::Error {
            message: message.into(),
        })
        .unwrap_or_else(|_| "error".to_string())
    }

    pub fn build_start() -> String {
        serde_json::to_string(&WsMessage::BuildStart).unwrap_or_else(|_| "building".to_string())
    }

    pub fn build_complete(duration_ms: u64) -> String {
        serde_json::to_string(&WsMessage::BuildComplete { duration_ms })
            .unwrap_or_else(|_| "done".to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_ws_message_serialization() {
        let msg = WsMessage::Error {
            message: "test error".to_string(),
        };
        let json = serde_json::to_string(&msg).unwrap();
        assert!(json.contains("Error"));
        assert!(json.contains("test error"));
    }
}
