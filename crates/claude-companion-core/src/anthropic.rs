//! Anthropic Messages API ⇄ OpenAI Chat Completions translation.
//!
//! Claude Code speaks `POST /v1/messages` (request/response JSON plus an
//! SSE event stream when `stream: true`). Upstream providers only speak
//! OpenAI Chat Completions, so this module converts both directions. The
//! upstream request is always non-streaming — the full reply is buffered
//! and re-emitted as Anthropic SSE events when the client asked to
//! stream, which keeps failover semantics identical to `/v1/chat/completions`.

use crate::types::{ChatCompletionRequest, ChatMessage};
use serde_json::{json, Map, Value};

/// Parsed `POST /v1/messages` body. Unknown fields pass through `extra`.
#[derive(Debug, Clone, serde::Deserialize)]
pub struct MessagesRequest {
    pub model: String,
    #[serde(default)]
    pub messages: Vec<Value>,
    #[serde(default)]
    pub system: Option<Value>,
    #[serde(default)]
    pub tools: Option<Vec<Value>>,
    #[serde(default)]
    pub tool_choice: Option<Value>,
    #[serde(default)]
    pub stream: Option<bool>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

/// Text of an Anthropic content value: a plain string, or the joined text
/// of `{type:"text"}` blocks. Other block types contribute nothing.
fn content_text(content: &Value) -> String {
    match content {
        Value::String(s) => s.clone(),
        Value::Array(blocks) => blocks
            .iter()
            .filter(|b| b.get("type").and_then(Value::as_str) == Some("text"))
            .filter_map(|b| b.get("text").and_then(Value::as_str))
            .collect::<Vec<_>>()
            .join("\n"),
        _ => String::new(),
    }
}

/// Anthropic image block → OpenAI `image_url` data-URL part.
fn image_part(block: &Value) -> Option<Value> {
    if block.get("type").and_then(Value::as_str) != Some("image") {
        return None;
    }
    let source = block.get("source")?;
    let (media_type, data) = match source.get("type").and_then(Value::as_str) {
        Some("base64") => (
            source.get("media_type").and_then(Value::as_str)?,
            source.get("data").and_then(Value::as_str)?,
        ),
        Some("url") => {
            // OpenAI accepts remote URLs directly; Anthropic "url" sources
            // are already full URLs.
            let url = source.get("url").and_then(Value::as_str)?;
            return Some(json!({"type": "image_url", "image_url": {"url": url}}));
        }
        _ => return None,
    };
    Some(json!({
        "type": "image_url",
        "image_url": {"url": format!("data:{media_type};base64,{data}")}
    }))
}

/// Convert one Anthropic message into zero or more OpenAI chat messages.
/// `tool_result` blocks become `role:"tool"` messages; `tool_use` blocks
/// on assistant messages become `tool_calls`.
fn convert_message(msg: &Value, out: &mut Vec<ChatMessage>) {
    let role = msg.get("role").and_then(Value::as_str).unwrap_or("user");
    let content = msg.get("content").cloned().unwrap_or(Value::Null);

    if role == "assistant" {
        let mut text_parts: Vec<Value> = Vec::new();
        let mut tool_calls: Vec<Value> = Vec::new();
        match &content {
            Value::String(s) => text_parts.push(json!({"type": "text", "text": s})),
            Value::Array(blocks) => {
                for b in blocks {
                    match b.get("type").and_then(Value::as_str) {
                        Some("text") => {
                            if let Some(t) = b.get("text").and_then(Value::as_str) {
                                text_parts.push(json!({"type": "text", "text": t}));
                            }
                        }
                        Some("tool_use") => {
                            let input = b.get("input").cloned().unwrap_or_else(|| json!({}));
                            tool_calls.push(json!({
                                "id": b.get("id").cloned().unwrap_or(Value::Null),
                                "type": "function",
                                "function": {
                                    "name": b.get("name").cloned().unwrap_or(Value::Null),
                                    "arguments": serde_json::to_string(&input).unwrap_or_default(),
                                }
                            }));
                        }
                        // thinking / redacted_thinking are Claude-only — drop.
                        _ => {}
                    }
                }
            }
            _ => {}
        }
        let only_text = !text_parts.is_empty()
            && text_parts
                .iter()
                .all(|p| p.get("type").and_then(Value::as_str) == Some("text"));
        let content_value = if text_parts.is_empty() {
            Value::Null
        } else if only_text && text_parts.len() == 1 {
            text_parts[0]["text"].clone()
        } else {
            Value::Array(text_parts)
        };
        out.push(ChatMessage {
            role: "assistant".into(),
            content: Some(content_value),
            name: None,
            tool_calls: if tool_calls.is_empty() {
                None
            } else {
                Some(tool_calls)
            },
            tool_call_id: None,
            extra: Default::default(),
        });
        return;
    }

    // user (and any other role) — text/images accumulate into content parts;
    // each tool_result becomes its own tool message.
    let mut parts: Vec<Value> = Vec::new();
    let flush = |out: &mut Vec<ChatMessage>, parts: &mut Vec<Value>| {
        if parts.is_empty() {
            return;
        }
        let only_text = parts
            .iter()
            .all(|p| p.get("type").and_then(Value::as_str) == Some("text"));
        let content_value = if only_text {
            Value::String(
                parts
                    .iter()
                    .filter_map(|p| p.get("text").and_then(Value::as_str))
                    .collect::<Vec<_>>()
                    .join("\n"),
            )
        } else {
            Value::Array(std::mem::take(parts))
        };
        if only_text {
            parts.clear();
        }
        out.push(ChatMessage {
            role: role.to_string(),
            content: Some(content_value),
            name: None,
            tool_calls: None,
            tool_call_id: None,
            extra: Default::default(),
        });
    };

    match &content {
        Value::String(s) => parts.push(json!({"type": "text", "text": s})),
        Value::Array(blocks) => {
            for b in blocks {
                match b.get("type").and_then(Value::as_str) {
                    Some("text") => {
                        if let Some(t) = b.get("text").and_then(Value::as_str) {
                            parts.push(json!({"type": "text", "text": t}));
                        }
                    }
                    Some("image") => {
                        if let Some(p) = image_part(b) {
                            parts.push(p);
                        }
                    }
                    Some("tool_result") => {
                        flush(out, &mut parts);
                        let tool_content = b.get("content").map(content_text).unwrap_or_default();
                        out.push(ChatMessage {
                            role: "tool".into(),
                            content: Some(Value::String(tool_content)),
                            name: None,
                            tool_calls: None,
                            tool_call_id: b
                                .get("tool_use_id")
                                .and_then(Value::as_str)
                                .map(str::to_string),
                            extra: Default::default(),
                        });
                    }
                    // thinking blocks inside user messages — drop.
                    _ => {}
                }
            }
        }
        _ => {}
    }
    flush(out, &mut parts);
}

/// Anthropic `tool_choice` → OpenAI form.
fn convert_tool_choice(tc: &Value) -> Value {
    match tc.get("type").and_then(Value::as_str) {
        Some("any") => json!("required"),
        Some("tool") => json!({
            "type": "function",
            "function": {"name": tc.get("name").cloned().unwrap_or(Value::Null)}
        }),
        Some("none") => json!("none"),
        _ => json!("auto"),
    }
}

/// Convert an Anthropic Messages request into an OpenAI
/// ChatCompletionRequest. `stream` is forced off — replies are buffered
/// and re-streamed in Anthropic format by the caller.
pub fn to_chat_request(req: &MessagesRequest) -> ChatCompletionRequest {
    let mut messages: Vec<ChatMessage> = Vec::new();

    if let Some(system) = &req.system {
        let text = content_text(system);
        if !text.is_empty() {
            messages.push(ChatMessage {
                role: "system".into(),
                content: Some(Value::String(text)),
                name: None,
                tool_calls: None,
                tool_call_id: None,
                extra: Default::default(),
            });
        }
    }
    for m in &req.messages {
        convert_message(m, &mut messages);
    }

    let mut extra = req.extra.clone();
    // stop_sequences → OpenAI `stop`; keep every other sampling param as-is
    // (upstream providers ignore fields they don't support).
    if let Some(Value::Array(stops)) = extra.remove("stop_sequences") {
        extra.insert("stop".into(), Value::Array(stops));
    }
    if let Some(tools) = &req.tools {
        let openai_tools: Vec<Value> = tools
            .iter()
            .map(|t| {
                json!({
                    "type": "function",
                    "function": {
                        "name": t.get("name").cloned().unwrap_or(Value::Null),
                        "description": t.get("description").cloned().unwrap_or(Value::Null),
                        "parameters": t.get("input_schema").cloned().unwrap_or_else(|| json!({"type":"object"})),
                    }
                })
            })
            .collect();
        extra.insert("tools".into(), Value::Array(openai_tools));
        if let Some(tc) = &req.tool_choice {
            extra.insert("tool_choice".into(), convert_tool_choice(tc));
        }
    }

    ChatCompletionRequest {
        model: req.model.clone(),
        messages,
        stream: Some(false),
        extra,
    }
}

/// Convert an OpenAI chat.completion JSON body into an Anthropic
/// `message` object.
pub fn from_chat_response(body: &Value, model: &str) -> Value {
    let choice = body
        .get("choices")
        .and_then(Value::as_array)
        .and_then(|c| c.first())
        .cloned()
        .unwrap_or_else(|| json!({}));
    let message = choice.get("message").cloned().unwrap_or_else(|| json!({}));

    let mut content: Vec<Value> = Vec::new();
    let text = match message.get("content") {
        Some(Value::String(s)) => s.clone(),
        Some(Value::Array(parts)) => parts
            .iter()
            .filter(|p| p.get("type").and_then(Value::as_str) == Some("text"))
            .filter_map(|p| p.get("text").and_then(Value::as_str))
            .collect::<Vec<_>>()
            .join("\n"),
        _ => String::new(),
    };
    if !text.is_empty() {
        content.push(json!({"type": "text", "text": text}));
    }

    let mut has_tool_use = false;
    if let Some(calls) = message.get("tool_calls").and_then(Value::as_array) {
        for c in calls {
            has_tool_use = true;
            let func = c.get("function").cloned().unwrap_or_else(|| json!({}));
            let input = func
                .get("arguments")
                .and_then(Value::as_str)
                .and_then(|s| serde_json::from_str::<Value>(s).ok())
                .unwrap_or_else(|| json!({}));
            content.push(json!({
                "type": "tool_use",
                "id": c.get("id").cloned().unwrap_or(Value::Null),
                "name": func.get("name").cloned().unwrap_or(Value::Null),
                "input": input,
            }));
        }
    }

    let stop_reason = match choice.get("finish_reason").and_then(Value::as_str) {
        Some("length") => "max_tokens",
        Some("tool_calls") | Some("function_call") => "tool_use",
        Some("content_filter") => "refusal",
        _ if has_tool_use => "tool_use",
        _ => "end_turn",
    };

    let usage = body.get("usage").cloned().unwrap_or_else(|| json!({}));
    let input_tokens = usage.get("prompt_tokens").cloned().unwrap_or(json!(0));
    let output_tokens = usage.get("completion_tokens").cloned().unwrap_or(json!(0));

    let id = body
        .get("id")
        .and_then(Value::as_str)
        .map(|s| format!("msg_{s}"))
        .unwrap_or_else(|| {
            format!(
                "msg_{}",
                std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .map(|d| d.as_nanos())
                    .unwrap_or_default()
            )
        });

    json!({
        "id": id,
        "type": "message",
        "role": "assistant",
        "model": model,
        "content": content,
        "stop_reason": stop_reason,
        "stop_sequence": Value::Null,
        "usage": {
            "input_tokens": input_tokens,
            "output_tokens": output_tokens,
        }
    })
}

/// Render an Anthropic `message` object as the SSE event sequence Claude
/// Code expects when `stream: true`.
pub fn sse_events(message: &Value) -> String {
    let mut out = String::new();
    let mut emit = |event: &str, data: Value| {
        out.push_str(&format!("event: {event}\ndata: {data}\n\n", data = data));
    };

    // message_start — same message shape with empty content.
    let mut start_msg = message.clone();
    if let Some(obj) = start_msg.as_object_mut() {
        obj.insert("content".into(), json!([]));
        obj.insert("stop_reason".into(), Value::Null);
        obj.insert("stop_sequence".into(), Value::Null);
        if let Some(u) = obj.get_mut("usage").and_then(Value::as_object_mut) {
            u.insert("output_tokens".into(), json!(0));
        }
    }
    emit(
        "message_start",
        json!({"type": "message_start", "message": start_msg}),
    );

    let content = message
        .get("content")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    for (index, block) in content.iter().enumerate() {
        let index = index as u64;
        match block.get("type").and_then(Value::as_str) {
            Some("text") => {
                emit(
                    "content_block_start",
                    json!({
                        "type": "content_block_start",
                        "index": index,
                        "content_block": {"type": "text", "text": ""}
                    }),
                );
                let text = block.get("text").and_then(Value::as_str).unwrap_or("");
                emit(
                    "content_block_delta",
                    json!({
                        "type": "content_block_delta",
                        "index": index,
                        "delta": {"type": "text_delta", "text": text}
                    }),
                );
            }
            Some("tool_use") => {
                emit(
                    "content_block_start",
                    json!({
                        "type": "content_block_start",
                        "index": index,
                        "content_block": {
                            "type": "tool_use",
                            "id": block.get("id").cloned().unwrap_or(Value::Null),
                            "name": block.get("name").cloned().unwrap_or(Value::Null),
                            "input": {}
                        }
                    }),
                );
                let input_json = serde_json::to_string(block.get("input").unwrap_or(&Value::Null))
                    .unwrap_or_default();
                emit(
                    "content_block_delta",
                    json!({
                        "type": "content_block_delta",
                        "index": index,
                        "delta": {"type": "input_json_delta", "partial_json": input_json}
                    }),
                );
            }
            _ => continue,
        }
        emit(
            "content_block_stop",
            json!({"type": "content_block_stop", "index": index}),
        );
    }

    let usage = message.get("usage").cloned().unwrap_or_else(|| json!({}));
    emit(
        "message_delta",
        json!({
            "type": "message_delta",
            "delta": {
                "stop_reason": message.get("stop_reason").cloned().unwrap_or(Value::Null),
                "stop_sequence": Value::Null,
            },
            "usage": {"output_tokens": usage.get("output_tokens").cloned().unwrap_or(json!(0))}
        }),
    );
    emit("message_stop", json!({"type": "message_stop"}));
    out
}

/// Anthropic-shaped error body.
pub fn error_body(kind: &str, message: impl Into<String>) -> Value {
    json!({
        "type": "error",
        "error": {"type": kind, "message": message.into()}
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn req(json: &str) -> MessagesRequest {
        serde_json::from_str(json).unwrap()
    }

    #[test]
    fn simple_text_roundtrip() {
        let r = req(r#"{
            "model": "m1",
            "max_tokens": 1024,
            "system": "be brief",
            "messages": [{"role": "user", "content": "hello"}]
        }"#);
        let chat = to_chat_request(&r);
        assert_eq!(chat.model, "m1");
        assert_eq!(chat.messages.len(), 2);
        assert_eq!(chat.messages[0].role, "system");
        assert_eq!(chat.messages[0].content, Some(json!("be brief")));
        assert_eq!(chat.messages[1].role, "user");
        assert_eq!(chat.extra["max_tokens"], json!(1024));
        assert_eq!(chat.stream, Some(false));
    }

    #[test]
    fn tool_use_and_result_translate() {
        let r = req(r#"{
            "model": "m",
            "messages": [
                {"role": "user", "content": "weather?"},
                {"role": "assistant", "content": [
                    {"type": "text", "text": "checking"},
                    {"type": "tool_use", "id": "toolu_1", "name": "get_weather",
                     "input": {"city": "Hanoi"}}
                ]},
                {"role": "user", "content": [
                    {"type": "tool_result", "tool_use_id": "toolu_1",
                     "content": "sunny"}
                ]}
            ],
            "tools": [{"name": "get_weather", "description": "d",
                       "input_schema": {"type": "object"}}]
        }"#);
        let chat = to_chat_request(&r);
        // system none; user, assistant(+tool_calls), tool
        assert_eq!(chat.messages.len(), 3);
        let asst = &chat.messages[1];
        assert_eq!(asst.role, "assistant");
        let calls = asst.tool_calls.as_ref().unwrap();
        assert_eq!(calls[0]["id"], json!("toolu_1"));
        assert_eq!(calls[0]["function"]["name"], json!("get_weather"));
        assert_eq!(
            calls[0]["function"]["arguments"],
            json!(r#"{"city":"Hanoi"}"#)
        );
        let tool = &chat.messages[2];
        assert_eq!(tool.role, "tool");
        assert_eq!(tool.tool_call_id.as_deref(), Some("toolu_1"));
        assert_eq!(tool.content, Some(json!("sunny")));
        // tools translated to OpenAI function form
        assert_eq!(chat.extra["tools"][0]["type"], json!("function"));
        assert_eq!(
            chat.extra["tools"][0]["function"]["parameters"]["type"],
            json!("object")
        );
    }

    #[test]
    fn stop_sequences_become_stop() {
        let r = req(r#"{
            "model": "m",
            "stop_sequences": ["END"],
            "messages": [{"role": "user", "content": "x"}]
        }"#);
        let chat = to_chat_request(&r);
        assert_eq!(chat.extra["stop"], json!(["END"]));
        assert!(chat.extra.get("stop_sequences").is_none());
    }

    #[test]
    fn openai_response_becomes_anthropic_message() {
        let body = json!({
            "id": "chatcmpl-1",
            "choices": [{
                "finish_reason": "tool_calls",
                "message": {
                    "role": "assistant",
                    "content": "let me check",
                    "tool_calls": [{
                        "id": "call_1",
                        "type": "function",
                        "function": {"name": "f", "arguments": "{\"a\":1}"}
                    }]
                }
            }],
            "usage": {"prompt_tokens": 10, "completion_tokens": 5}
        });
        let msg = from_chat_response(&body, "m");
        assert_eq!(msg["type"], json!("message"));
        assert_eq!(msg["role"], json!("assistant"));
        assert_eq!(msg["stop_reason"], json!("tool_use"));
        assert_eq!(msg["content"][0]["type"], json!("text"));
        assert_eq!(msg["content"][0]["text"], json!("let me check"));
        assert_eq!(msg["content"][1]["type"], json!("tool_use"));
        assert_eq!(msg["content"][1]["name"], json!("f"));
        assert_eq!(msg["content"][1]["input"], json!({"a": 1}));
        assert_eq!(msg["usage"]["input_tokens"], json!(10));
        assert_eq!(msg["usage"]["output_tokens"], json!(5));
        assert_eq!(msg["id"], json!("msg_chatcmpl-1"));
    }

    #[test]
    fn sse_emits_full_event_sequence() {
        let body = json!({
            "id": "c1",
            "choices": [{"finish_reason": "stop",
                "message": {"role": "assistant", "content": "hi there"}}],
            "usage": {"prompt_tokens": 3, "completion_tokens": 2}
        });
        let msg = from_chat_response(&body, "m");
        let sse = sse_events(&msg);
        for ev in [
            "message_start",
            "content_block_start",
            "content_block_delta",
            "content_block_stop",
            "message_delta",
            "message_stop",
        ] {
            assert!(sse.contains(&format!("event: {ev}")), "missing {ev}");
        }
        assert!(sse.contains("hi there"));
        assert!(sse.contains("\"stop_reason\":\"end_turn\""));
    }
}
