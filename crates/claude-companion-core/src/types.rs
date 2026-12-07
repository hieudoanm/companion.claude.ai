//! OpenAI wire types. Requests keep unknown fields via `#[serde(flatten)]`
//! extra maps so provider-specific parameters pass through untouched.

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use std::collections::BTreeMap;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChatMessage {
    pub role: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub content: Option<Value>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tool_calls: Option<Vec<Value>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tool_call_id: Option<String>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChatCompletionRequest {
    pub model: String,
    pub messages: Vec<ChatMessage>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stream: Option<bool>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

/// `POST /v1/embeddings` — OpenAI embeddings request. `input`,
/// `encoding_format`, `dimensions`, etc. pass through `extra` untouched.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EmbeddingsRequest {
    pub model: String,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModelEntry {
    pub id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub owned_by: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub context_length: Option<u64>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub providers: BTreeMap<String, ProviderModelInfo>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProviderModelInfo {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub key_label: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub upstream_model: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModelsResponse {
    pub object: String,
    pub data: Vec<ModelEntry>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ErrorResponse {
    pub error: ErrorBody,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ErrorBody {
    pub message: String,
    #[serde(rename = "type", default)]
    pub kind: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub code: Option<String>,
}

impl ErrorResponse {
    pub fn new(message: impl Into<String>) -> Self {
        Self {
            error: ErrorBody {
                message: message.into(),
                kind: Some("server_error".into()),
                code: None,
            },
        }
    }

    pub fn bad_request(message: impl Into<String>) -> Self {
        Self {
            error: ErrorBody {
                message: message.into(),
                kind: Some("invalid_request_error".into()),
                code: Some("bad_request".into()),
            },
        }
    }

    pub fn model_not_found(model: &str) -> Self {
        Self {
            error: ErrorBody {
                message: format!("model '{model}' is not available on any configured provider"),
                kind: Some("invalid_request_error".into()),
                code: Some("model_not_found".into()),
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn chat_request_preserves_unknown_fields() {
        let json = r#"{
            "model": "gpt-4o-mini",
            "messages": [{"role": "user", "content": "hi"}],
            "temperature": 0.7,
            "response_format": {"type": "json_object"}
        }"#;
        let req: ChatCompletionRequest = serde_json::from_str(json).unwrap();
        assert_eq!(req.model, "gpt-4o-mini");
        assert_eq!(req.messages.len(), 1);
        assert_eq!(req.stream, None);
        // Provider-specific params must survive the round trip untouched.
        assert_eq!(req.extra["temperature"], json!(0.7));
        assert_eq!(req.extra["response_format"]["type"], json!("json_object"));
        let out = serde_json::to_value(&req).unwrap();
        assert_eq!(out["temperature"], json!(0.7));
        assert_eq!(out["model"], json!("gpt-4o-mini"));
    }

    #[test]
    fn chat_message_roundtrip_with_tool_fields() {
        let json = r#"{
            "role": "assistant",
            "content": null,
            "tool_calls": [{"id": "call_1", "type": "function"}],
            "extra_field": true
        }"#;
        let msg: ChatMessage = serde_json::from_str(json).unwrap();
        assert_eq!(msg.role, "assistant");
        assert!(msg.content.is_none());
        assert_eq!(msg.tool_calls.as_ref().unwrap().len(), 1);
        assert_eq!(msg.extra["extra_field"], json!(true));
        // content: null serializes back as absent (skip_serializing_if).
        let out = serde_json::to_value(&msg).unwrap();
        assert!(out.get("content").is_none());
        assert!(out.get("name").is_none());
    }

    #[test]
    fn error_response_shapes() {
        let e = ErrorResponse::bad_request("bad model");
        let v = serde_json::to_value(&e).unwrap();
        assert_eq!(v["error"]["type"], json!("invalid_request_error"));
        assert_eq!(v["error"]["code"], json!("bad_request"));

        let e = ErrorResponse::model_not_found("nope");
        let v = serde_json::to_value(&e).unwrap();
        assert_eq!(v["error"]["code"], json!("model_not_found"));
        assert!(v["error"]["message"].as_str().unwrap().contains("nope"));

        let e = ErrorResponse::new("boom");
        let v = serde_json::to_value(&e).unwrap();
        assert_eq!(v["error"]["type"], json!("server_error"));
    }

    #[test]
    fn model_entry_skips_empty_providers() {
        let m = ModelEntry {
            id: "m".into(),
            owned_by: None,
            context_length: None,
            providers: BTreeMap::new(),
        };
        let v = serde_json::to_value(&m).unwrap();
        assert_eq!(v, json!({"id": "m"}));
    }
}
