//! # types
//!
//! Core data structures used for interacting with the GitHub Models API.
//!
//! This module defines the request and response types for chat-based model inference,
//! including message formatting and response parsing. These types are used by the
//! `GHModels` client to send prompts and receive completions.

use serde::{Deserialize, Serialize};

/// Represents a single message in a chat conversation.
///
/// Each message has a `role` (e.g., `"system"`, `"user"`, or `"assistant"`)
/// and a `content` string containing the message text.
#[derive(Serialize, Deserialize)]
pub struct ChatMessage {
    pub role: String,
    pub content: String,
}

/// The top-level response returned from the GitHub Models API.
///
/// Contains a list of `ChatChoice` objects representing possible completions.
#[derive(Deserialize)]
pub struct ChatResponse {
    pub choices: Vec<ChatChoice>,
}

/// Represents a single completion choice returned by the model.
///
/// Each choice contains a `ChatMessage` with the model's response.
#[derive(Deserialize)]
pub struct ChatChoice {
    pub message: ChatMessage,
}
