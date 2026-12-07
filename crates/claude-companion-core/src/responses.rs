//! OpenAI Responses API (`POST /v1/responses`) ⇄ Chat Completions
//! translation. Codex CLI and other Responses-API clients speak this
//! surface; upstream providers only speak Chat Completions. Like the
//! Anthropic endpoint, the upstream request is always non-streaming —
//! the buffered reply is re-emitted as Responses SSE events when the
//! client asked to stream.

use crate::types::{ChatCompletionRequest, ChatMessage};
use serde_json::{json, Map, Value};

/// Parsed `POST /v1/responses` body. Unknown fields pass through `extra`.
#[derive(Debug, Clone, serde::Deserialize)]
pub struct ResponsesRequest {
    pub model: String,
    /// String shorthand or an array of input items.
    #[serde(default)]
    pub input: Option<Value>,
    /// System-level instructions (Codex sends its agent prompt here).
    #[serde(default)]
    pub instructions: Option<Value>,
    #[serde(default)]
    pub tools: Option<Vec<Value>>,
    #[serde(default)]
    pub tool_choice: Option<Value>,
    #[serde(default)]
    pub stream: Option<bool>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

/// Text of a Responses content value: a plain string, or the joined text
/// of `*_text` parts (`input_text`, `output_text`, `text`).
fn content_text(content: &Value) -> String {
    match content {
        Value::String(s) => s.clone(),
        Value::Array(parts) => parts
            .iter()
            .filter(|p| {
                p.get("type")
                    .and_then(Value::as_str)
                    .map(|t| t.ends_with("_text") || t == "text")
                    .unwrap_or(false)
            })
            .filter_map(|p| p.get("text").and_then(Value::as_str))
            .collect::<Vec<_>>()
            .join("\n"),
        _ => String::new(),
    }
}

/// `input_image` part → OpenAI `image_url` part. `image_url` may be a
/// plain string or `{url: ...}`; file ids and detail hints are dropped.
fn image_part(part: &Value) -> Option<Value> {
    if part.get("type").and_then(Value::as_str) != Some("input_image") {
        return None;
    }
    let url = match part.get("image_url") {
        Some(Value::String(s)) => s.clone(),
        Some(v) => v.get("url").and_then(Value::as_str)?.to_string(),
        None => return None,
    };
    Some(json!({"type": "image_url", "image_url": {"url": url}}))
}

fn push_message(out: &mut Vec<ChatMessage>, role: &str, content: Value) {
    out.push(ChatMessage {
        role: role.to_string(),
        content: Some(content),
        name: None,
        tool_calls: None,
        tool_call_id: None,
        extra: Default::default(),
    });
}

/// Convert one Responses input item into zero or more Chat Messages.
fn convert_item(item: &Value, out: &mut Vec<ChatMessage>) {
    let kind = item.get("type").and_then(Value::as_str).unwrap_or("");
    match kind {
        "function_call" => {
            let call_id = item
                .get("call_id")
                .or_else(|| item.get("id"))
                .cloned()
                .unwrap_or(Value::Null);
            let args = match item.get("arguments") {
                Some(Value::String(s)) => Value::String(s.clone()),
                Some(v) => Value::String(serde_json::to_string(v).unwrap_or_default()),
                None => json!("{}"),
            };
            out.push(ChatMessage {
                role: "assistant".into(),
                content: None,
                name: None,
                tool_calls: Some(vec![json!({
                    "id": call_id,
                    "type": "function",
                    "function": {
                        "name": item.get("name").cloned().unwrap_or(Value::Null),
                        "arguments": args,
                    }
                })]),
                tool_call_id: None,
                extra: Default::default(),
            });
        }
        "function_call_output" => {
            push_message(
                out,
                "tool",
                Value::String(content_text(item.get("output").unwrap_or(&Value::Null))),
            );
            if let Some(last) = out.last_mut() {
                last.tool_call_id = item
                    .get("call_id")
                    .and_then(Value::as_str)
                    .map(str::to_string);
            }
        }
        // reasoning / item_reference / other server-side items: drop.
        "reasoning" | "item_reference" => {}
        // "message" items and bare {role, content} objects.
        _ => {
            let role = item.get("role").and_then(Value::as_str).unwrap_or("user");
            let role = if role == "developer" { "system" } else { role };
            let content = item.get("content").cloned().unwrap_or(Value::Null);
            match &content {
                Value::String(s) => push_message(out, role, Value::String(s.clone())),
                Value::Array(parts) => {
                    let mut chat_parts: Vec<Value> = Vec::new();
                    for p in parts {
                        let ptype = p.get("type").and_then(Value::as_str).unwrap_or("");
                        if ptype.ends_with("_text") || ptype == "text" {
                            if let Some(t) = p.get("text").and_then(Value::as_str) {
                                chat_parts.push(json!({"type": "text", "text": t}));
                            }
                        } else if ptype == "input_image" {
                            if let Some(ip) = image_part(p) {
                                chat_parts.push(ip);
                            }
                        }
                        // input_file / input_audio etc. — drop.
                    }
                    if chat_parts.is_empty() {
                        push_message(out, role, Value::String(String::new()));
                    } else {
                        let only_text = chat_parts
                            .iter()
                            .all(|p| p.get("type").and_then(Value::as_str) == Some("text"));
                        if only_text {
                            let text = chat_parts
                                .iter()
                                .filter_map(|p| p.get("text").and_then(Value::as_str))
                                .collect::<Vec<_>>()
                                .join("\n");
                            push_message(out, role, Value::String(text));
                        } else {
                            push_message(out, role, Value::Array(chat_parts));
                        }
                    }
                }
                _ => push_message(out, role, Value::String(String::new())),
            }
        }
    }
}

/// Responses `tool_choice` → Chat Completions form.
fn convert_tool_choice(tc: &Value) -> Value {
    match tc {
        Value::String(s) => json!(s),
        Value::Object(_) => match tc.get("type").and_then(Value::as_str) {
            Some("function") => json!({
                "type": "function",
                "function": {"name": tc.get("name").cloned().unwrap_or(Value::Null)}
            }),
            _ => json!("auto"),
        },
        _ => json!("auto"),
    }
}

/// Convert a Responses request into a ChatCompletionRequest. `stream` is
/// forced off — replies are buffered and re-streamed in Responses format
/// by the caller.
pub fn to_chat_request(req: &ResponsesRequest) -> ChatCompletionRequest {
    let mut messages: Vec<ChatMessage> = Vec::new();

    if let Some(inst) = &req.instructions {
        let text = content_text(inst);
        if !text.is_empty() {
            push_message(&mut messages, "system", Value::String(text));
        }
    }
    match &req.input {
        Some(Value::String(s)) => push_message(&mut messages, "user", Value::String(s.clone())),
        Some(Value::Array(items)) => {
            for item in items {
                convert_item(item, &mut messages);
            }
        }
        _ => {}
    }

    let mut extra = req.extra.clone();
    // Drop Responses-only fields the chat API doesn't understand.
    for key in [
        "input",
        "instructions",
        "tools",
        "tool_choice",
        "stream",
        "store",
        "include",
        "background",
        "previous_response_id",
        "truncation",
        "service_tier",
        "reasoning",
    ] {
        extra.remove(key);
    }
    // max_output_tokens → max_tokens (chat API naming).
    if let Some(v) = extra.remove("max_output_tokens") {
        if !extra.contains_key("max_tokens") && !extra.contains_key("max_completion_tokens") {
            extra.insert("max_tokens".into(), v);
        }
    }
    // reasoning.effort → reasoning_effort (honoured by several providers).
    if let Some(effort) = req
        .extra
        .get("reasoning")
        .and_then(|r| r.get("effort"))
        .cloned()
    {
        extra.insert("reasoning_effort".into(), effort);
    }
    if let Some(tools) = &req.tools {
        let chat_tools: Vec<Value> = tools
            .iter()
            .filter(|t| t.get("type").and_then(Value::as_str) == Some("function"))
            .map(|t| {
                json!({
                    "type": "function",
                    "function": {
                        "name": t.get("name").cloned().unwrap_or(Value::Null),
                        "description": t.get("description").cloned().unwrap_or(Value::Null),
                        "parameters": t.get("parameters").cloned()
                            .unwrap_or_else(|| json!({"type":"object","properties":{}})),
                        "strict": t.get("strict").cloned().unwrap_or(Value::Null),
                    }
                })
            })
            .collect();
        if !chat_tools.is_empty() {
            extra.insert("tools".into(), Value::Array(chat_tools));
            if let Some(tc) = &req.tool_choice {
                extra.insert("tool_choice".into(), convert_tool_choice(tc));
            }
        }
    }

    ChatCompletionRequest {
        model: req.model.clone(),
        messages,
        stream: Some(false),
        extra,
    }
}

fn unix_now() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or_default()
}

fn response_id(body: &Value) -> String {
    body.get("id")
        .and_then(Value::as_str)
        .map(|s| format!("resp_{s}"))
        .unwrap_or_else(|| format!("resp_{}", unix_now()))
}

/// Convert an OpenAI chat.completion JSON body into a Responses API
/// `response` object.
pub fn from_chat_response(body: &Value, model: &str) -> Value {
    let choice = body
        .get("choices")
        .and_then(Value::as_array)
        .and_then(|c| c.first())
        .cloned()
        .unwrap_or_else(|| json!({}));
    let message = choice.get("message").cloned().unwrap_or_else(|| json!({}));
    let resp_id = response_id(body);

    let mut output: Vec<Value> = Vec::new();
    let mut item_index = 0u64;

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
    let has_calls = message
        .get("tool_calls")
        .and_then(Value::as_array)
        .map(|c| !c.is_empty())
        .unwrap_or(false);
    if !text.is_empty() || !has_calls {
        output.push(json!({
            "id": format!("msg_{item_index}"),
            "type": "message",
            "status": "completed",
            "role": "assistant",
            "content": [{
                "type": "output_text",
                "text": text,
                "annotations": []
            }]
        }));
        item_index += 1;
    }
    if let Some(calls) = message.get("tool_calls").and_then(Value::as_array) {
        for c in calls {
            let func = c.get("function").cloned().unwrap_or_else(|| json!({}));
            output.push(json!({
                "id": format!("fc_{item_index}"),
                "type": "function_call",
                "status": "completed",
                "call_id": c.get("id").cloned().unwrap_or(Value::Null),
                "name": func.get("name").cloned().unwrap_or(Value::Null),
                "arguments": func.get("arguments").cloned().unwrap_or_else(|| json!("{}")),
            }));
            item_index += 1;
        }
    }

    let finish = choice.get("finish_reason").and_then(Value::as_str);
    let (status, incomplete) = match finish {
        Some("length") => ("incomplete", json!({"reason": "max_output_tokens"})),
        _ => ("completed", Value::Null),
    };

    let usage = body.get("usage").cloned().unwrap_or_else(|| json!({}));
    let input_tokens = usage.get("prompt_tokens").cloned().unwrap_or(json!(0));
    let output_tokens = usage.get("completion_tokens").cloned().unwrap_or(json!(0));
    let total = input_tokens
        .as_u64()
        .zip(output_tokens.as_u64())
        .map(|(i, o)| json!(i + o))
        .unwrap_or(Value::Null);

    json!({
        "id": resp_id,
        "object": "response",
        "created_at": unix_now(),
        "status": status,
        "model": model,
        "output": output,
        "incomplete_details": incomplete,
        "error": Value::Null,
        "usage": {
            "input_tokens": input_tokens,
            "output_tokens": output_tokens,
            "total_tokens": total,
        }
    })
}

/// Render a Responses `response` object as the SSE event sequence
/// Responses-API clients (Codex) expect when `stream: true`. The full
/// text/arguments are emitted in one delta — upstream replies are
/// buffered, so there are no incremental tokens to replay.
pub fn sse_events(response: &Value) -> String {
    let mut out = String::new();
    let mut emit = |event: &str, data: Value| {
        out.push_str(&format!("event: {event}\ndata: {data}\n\n", data = data));
    };

    let mut lifecycle = response.clone();
    if let Some(obj) = lifecycle.as_object_mut() {
        obj.insert("status".into(), json!("in_progress"));
        obj.insert("output".into(), json!([]));
        obj.insert("incomplete_details".into(), Value::Null);
    }
    emit(
        "response.created",
        json!({"type": "response.created", "response": lifecycle}),
    );
    emit(
        "response.in_progress",
        json!({"type": "response.in_progress", "response": lifecycle}),
    );

    let output = response
        .get("output")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    for (index, item) in output.iter().enumerate() {
        let index = index as u64;
        emit(
            "response.output_item.added",
            json!({
                "type": "response.output_item.added",
                "output_index": index,
                "item": {"id": item.get("id").cloned().unwrap_or(Value::Null),
                         "type": item.get("type").cloned().unwrap_or(Value::Null),
                         "status": "in_progress",
                         "role": item.get("role").cloned().unwrap_or(Value::Null),
                         "content": []}
            }),
        );
        match item.get("type").and_then(Value::as_str) {
            Some("message") => {
                let text = item
                    .get("content")
                    .and_then(Value::as_array)
                    .and_then(|c| c.first())
                    .and_then(|p| p.get("text"))
                    .and_then(Value::as_str)
                    .unwrap_or("");
                let item_id = item.get("id").cloned().unwrap_or(Value::Null);
                emit(
                    "response.content_part.added",
                    json!({
                        "type": "response.content_part.added",
                        "item_id": item_id,
                        "output_index": index,
                        "content_index": 0,
                        "part": {"type": "output_text", "text": "", "annotations": []}
                    }),
                );
                emit(
                    "response.output_text.delta",
                    json!({
                        "type": "response.output_text.delta",
                        "item_id": item_id,
                        "output_index": index,
                        "content_index": 0,
                        "delta": text
                    }),
                );
                emit(
                    "response.output_text.done",
                    json!({
                        "type": "response.output_text.done",
                        "item_id": item_id,
                        "output_index": index,
                        "content_index": 0,
                        "text": text
                    }),
                );
                emit(
                    "response.content_part.done",
                    json!({
                        "type": "response.content_part.done",
                        "item_id": item_id,
                        "output_index": index,
                        "content_index": 0,
                        "part": {"type": "output_text", "text": text, "annotations": []}
                    }),
                );
            }
            Some("function_call") => {
                let args = item
                    .get("arguments")
                    .and_then(Value::as_str)
                    .unwrap_or("{}");
                let item_id = item.get("id").cloned().unwrap_or(Value::Null);
                emit(
                    "response.function_call_arguments.delta",
                    json!({
                        "type": "response.function_call_arguments.delta",
                        "item_id": item_id,
                        "output_index": index,
                        "delta": args
                    }),
                );
                emit(
                    "response.function_call_arguments.done",
                    json!({
                        "type": "response.function_call_arguments.done",
                        "item_id": item_id,
                        "output_index": index,
                        "arguments": args
                    }),
                );
            }
            _ => {}
        }
        emit(
            "response.output_item.done",
            json!({
                "type": "response.output_item.done",
                "output_index": index,
                "item": item
            }),
        );
    }

    emit(
        "response.completed",
        json!({"type": "response.completed", "response": response}),
    );
    out
}

/// Responses-shaped error body.
pub fn error_body(kind: &str, message: impl Into<String>) -> Value {
    json!({
        "error": {
            "type": kind,
            "message": message.into(),
            "param": Value::Null,
            "code": kind,
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn req(json: &str) -> ResponsesRequest {
        serde_json::from_str(json).unwrap()
    }

    #[test]
    fn string_input_and_instructions() {
        let r = req(r#"{
            "model": "m1",
            "instructions": "be brief",
            "input": "hello",
            "max_output_tokens": 256
        }"#);
        let chat = to_chat_request(&r);
        assert_eq!(chat.messages.len(), 2);
        assert_eq!(chat.messages[0].role, "system");
        assert_eq!(chat.messages[0].content, Some(json!("be brief")));
        assert_eq!(chat.messages[1].role, "user");
        assert_eq!(chat.messages[1].content, Some(json!("hello")));
        assert_eq!(chat.extra["max_tokens"], json!(256));
        assert!(chat.extra.get("max_output_tokens").is_none());
        assert_eq!(chat.stream, Some(false));
    }

    #[test]
    fn item_input_with_function_call_roundtrip() {
        let r = req(r#"{
            "model": "m",
            "input": [
                {"type": "message", "role": "user",
                 "content": [{"type": "input_text", "text": "weather?"}]},
                {"type": "function_call", "call_id": "call_1", "name": "get_weather",
                 "arguments": "{\"city\":\"Hanoi\"}"},
                {"type": "function_call_output", "call_id": "call_1",
                 "output": "sunny"},
                {"type": "reasoning", "summary": []}
            ]
        }"#);
        let chat = to_chat_request(&r);
        // user, assistant(tool_call), tool — reasoning dropped
        assert_eq!(chat.messages.len(), 3);
        assert_eq!(chat.messages[1].role, "assistant");
        let calls = chat.messages[1].tool_calls.as_ref().unwrap();
        assert_eq!(calls[0]["id"], json!("call_1"));
        assert_eq!(calls[0]["function"]["name"], json!("get_weather"));
        assert_eq!(chat.messages[2].role, "tool");
        assert_eq!(chat.messages[2].tool_call_id.as_deref(), Some("call_1"));
        assert_eq!(chat.messages[2].content, Some(json!("sunny")));
    }

    #[test]
    fn tools_and_tool_choice_translate() {
        let r = req(r#"{
            "model": "m",
            "input": "hi",
            "tools": [{"type": "function", "name": "f", "description": "d",
                       "parameters": {"type": "object"}, "strict": true},
                      {"type": "web_search"}],
            "tool_choice": {"type": "function", "name": "f"}
        }"#);
        let chat = to_chat_request(&r);
        // web_search (non-function) dropped
        assert_eq!(chat.extra["tools"].as_array().unwrap().len(), 1);
        assert_eq!(chat.extra["tools"][0]["function"]["name"], json!("f"));
        assert_eq!(chat.extra["tool_choice"]["function"]["name"], json!("f"));
    }

    #[test]
    fn reasoning_effort_maps() {
        let r = req(r#"{
            "model": "m", "input": "hi",
            "reasoning": {"effort": "low"}
        }"#);
        let chat = to_chat_request(&r);
        assert_eq!(chat.extra["reasoning_effort"], json!("low"));
        assert!(chat.extra.get("reasoning").is_none());
    }

    #[test]
    fn chat_response_becomes_response_object() {
        let body = json!({
            "id": "chatcmpl-1",
            "choices": [{"finish_reason": "stop", "message": {
                "role": "assistant", "content": "hi there"}}],
            "usage": {"prompt_tokens": 10, "completion_tokens": 5}
        });
        let resp = from_chat_response(&body, "m");
        assert_eq!(resp["object"], json!("response"));
        assert_eq!(resp["id"], json!("resp_chatcmpl-1"));
        assert_eq!(resp["status"], json!("completed"));
        assert_eq!(resp["output"][0]["type"], json!("message"));
        assert_eq!(resp["output"][0]["content"][0]["text"], json!("hi there"));
        assert_eq!(resp["usage"]["total_tokens"], json!(15));
    }

    #[test]
    fn function_call_output_items() {
        let body = json!({
            "id": "c2",
            "choices": [{"finish_reason": "tool_calls", "message": {
                "role": "assistant", "content": null,
                "tool_calls": [{"id": "call_9", "type": "function",
                    "function": {"name": "f", "arguments": "{\"a\":1}"}}]}}],
            "usage": {}
        });
        let resp = from_chat_response(&body, "m");
        assert_eq!(resp["output"][0]["type"], json!("function_call"));
        assert_eq!(resp["output"][0]["call_id"], json!("call_9"));
        assert_eq!(resp["output"][0]["arguments"], json!("{\"a\":1}"));
    }

    #[test]
    fn sse_emits_lifecycle_and_completion() {
        let resp = from_chat_response(
            &json!({
                "id": "c3",
                "choices": [{"finish_reason": "stop",
                    "message": {"role": "assistant", "content": "ok"}}],
                "usage": {}
            }),
            "m",
        );
        let sse = sse_events(&resp);
        for ev in [
            "response.created",
            "response.in_progress",
            "response.output_item.added",
            "response.content_part.added",
            "response.output_text.delta",
            "response.output_text.done",
            "response.completed",
        ] {
            assert!(sse.contains(&format!("event: {ev}")), "missing {ev}");
        }
        assert!(sse.contains("\"delta\":\"ok\"") || sse.contains("\"delta\": \"ok\""));
    }
}
