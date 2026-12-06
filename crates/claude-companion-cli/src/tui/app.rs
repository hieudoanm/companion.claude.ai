//! `claude-companion tui` — interactive chat client. Sends messages through the
//! in-process failover router (same path as `/v1/chat/completions`), so key
//! benches and provider failover apply here too. Ported from omni's
//! `openrouter code` TUI, minus the agentic tool-call loop.

use crate::tui::chat::{self, ChatInput, ChatLog, ChatView, Role};
use crate::tui::{key_name, AppEvent, TuiApp};
use anyhow::Result;
use claude_companion_core::router::{Router, RouterError, UpstreamReply};
use claude_companion_core::server::AppState;
use claude_companion_core::types::{ChatCompletionRequest, ChatMessage, ModelEntry};
use ratatui::text::Line;
use serde_json::{Map, Value};
use std::sync::mpsc::{channel, Receiver};
use std::sync::Arc;
use std::time::{Duration, Instant};

enum AsyncMsg {
    Chat(Result<Value, String>),
    Models(Vec<ModelEntry>),
}

pub struct App {
    log: ChatLog,
    input: ChatInput,
    messages: Vec<ChatMessage>,
    model: String,
    models: Vec<ModelEntry>,
    loading: bool,
    tokens: i64,
    rx: Option<Receiver<AsyncMsg>>,
    waiting_prefix: bool,
    spinner_start: Instant,
    state: AppState,
}

const COMMANDS: &[(&str, &str)] = &[
    ("/help", "Show commands"),
    ("/models", "List catalog models"),
    ("/model", "Switch model (/model N or /model <id>)"),
    ("/new", "Clear conversation"),
    ("/undo", "Remove last exchange"),
    ("/usage", "Token usage totals"),
    ("/exit", "Quit"),
];

const HELP: &str = "Slash commands:\n\
- /help     - Show help\n\
- /models   - List catalog models\n\
- /model N  - Switch to model by number (after /models)\n\
- /model ID - Switch by model id or unique substring\n\
- /new      - Clear conversation\n\
- /undo     - Remove last exchange\n\
- /usage    - Token usage totals\n\
- /exit     - Quit";

pub fn run(state: AppState, model: String) -> Result<()> {
    let mut app = App {
        log: ChatLog::new(),
        input: ChatInput::new(),
        messages: Vec::new(),
        model: model.clone(),
        models: Vec::new(),
        loading: false,
        tokens: 0,
        rx: None,
        waiting_prefix: false,
        spinner_start: Instant::now(),
        state,
    };
    app.log.push(
        Role::Assistant,
        format!(
            "claude-companion — {model}\n\nType a message, or /help for commands. /exit to quit."
        ),
    );
    crate::tui::run(app)
}

fn user_message(text: &str) -> ChatMessage {
    ChatMessage {
        role: "user".into(),
        content: Some(Value::String(text.to_string())),
        name: None,
        tool_calls: None,
        tool_call_id: None,
        extra: Map::new(),
    }
}

/// Extract displayable text from an OpenAI message `content` value, which may
/// be a plain string or an array of typed parts.
fn content_text(content: Option<&Value>) -> String {
    match content {
        Some(Value::String(s)) => s.clone(),
        Some(Value::Array(parts)) => parts
            .iter()
            .filter_map(|p| p.get("text").and_then(|t| t.as_str()))
            .collect::<Vec<_>>()
            .join("\n"),
        _ => String::new(),
    }
}

impl App {
    fn send_to_api(&mut self) {
        self.loading = true;
        self.spinner_start = Instant::now();
        let req = ChatCompletionRequest {
            model: self.model.clone(),
            messages: self.messages.clone(),
            stream: None,
            extra: Map::new(),
        };
        let router: Arc<Router> = self.state.router.clone();
        let store = self.state.store.clone();
        let (tx, rx) = channel::<AsyncMsg>();
        tokio::spawn(async move {
            let guard = store.read().await;
            let res = match router.chat_completions(&guard, &req).await {
                Ok(UpstreamReply::Json { status, body }) => {
                    if (200..300).contains(&status) {
                        Ok(body)
                    } else {
                        Err(format!("HTTP {status}: {}", body))
                    }
                }
                Ok(UpstreamReply::Stream { .. }) => Err("unexpected stream reply".into()),
                Err(RouterError::ModelNotFound(m)) => {
                    Err(format!("model '{m}' not served by any configured provider"))
                }
                Err(RouterError::NoCredentials(m)) => Err(format!(
                    "no credentials for providers serving '{m}' — run `claude-companion keys add`"
                )),
                Err(RouterError::AllFailed(m)) => Err(format!("all upstream attempts failed: {m}")),
            };
            let _ = tx.send(AsyncMsg::Chat(res));
        });
        self.rx = Some(rx);
    }

    fn append_user_message(&mut self, text: &str) {
        self.messages.push(user_message(text));
        self.log.push(Role::User, text);
    }

    fn fetch_models(&mut self) {
        let catalog = self.state.catalog.clone();
        let (tx, rx) = channel();
        tokio::spawn(async move {
            let _ = tx.send(AsyncMsg::Models(catalog.models().await));
        });
        self.rx = Some(rx);
    }

    fn switch_model(&mut self, model: String) {
        if model == self.model {
            self.log
                .push(Role::Assistant, format!("Already using `{model}`"));
        } else {
            self.model = model.clone();
            self.messages.clear();
            self.log
                .push(Role::Assistant, format!("Switched to `{model}`"));
        }
    }

    fn handle_slash(&mut self, cmd: &str) -> bool {
        let parts: Vec<&str> = cmd.split_whitespace().collect();
        match parts[0] {
            "/help" => self.log.push(Role::Assistant, HELP),
            "/models" => {
                self.log.push(Role::Assistant, "Fetching catalog models...");
                self.fetch_models();
            }
            "/model" => {
                if parts.len() < 2 {
                    self.log.push(
                        Role::Error,
                        "Usage: /model N or /model <id>  (run /models first for the list)",
                    )
                } else {
                    self.handle_model_arg(parts[1]);
                }
            }
            "/new" => {
                self.messages.clear();
                self.log.clear();
            }
            "/undo" => {
                if let Some(pos) = self.messages.iter().rposition(|m| m.role == "user") {
                    self.messages.truncate(pos);
                }
                if self.log.len() >= 2 {
                    self.log.truncate(self.log.len() - 2);
                } else if self.log.len() == 1 {
                    self.log.clear();
                }
            }
            "/usage" => {
                let s = claude_companion_core::usage::summary();
                self.log.push(
                    Role::Assistant,
                    claude_companion_core::usage::format_summary(&s),
                );
            }
            "/exit" => return true,
            other => self
                .log
                .push(Role::Error, format!("Unknown command: {other}\nTry /help")),
        }
        false
    }

    fn handle_model_arg(&mut self, arg: &str) {
        if let Ok(n) = arg.parse::<usize>() {
            if n >= 1 && n <= self.models.len() {
                let m = self.models[n - 1].id.clone();
                self.switch_model(m);
            } else {
                self.log.push(
                    Role::Error,
                    format!("No model #{n} — run /models to see the list"),
                );
            }
            return;
        }
        let q = arg.to_lowercase();
        let exact: Vec<&ModelEntry> = self
            .models
            .iter()
            .filter(|m| m.id.to_lowercase() == q)
            .collect();
        if let [m] = exact.as_slice() {
            self.switch_model(m.id.clone());
            return;
        }
        let matches: Vec<&ModelEntry> = self
            .models
            .iter()
            .filter(|m| m.id.to_lowercase().contains(&q))
            .collect();
        match matches.len() {
            0 => self.log.push(
                Role::Error,
                format!("No model matching '{arg}' — run /models to list the catalog"),
            ),
            1 => self.switch_model(matches[0].id.clone()),
            _ => {
                let mut buf = format!("'{arg}' matches {} models:\n", matches.len());
                for m in matches.iter().take(10) {
                    buf.push_str(&format!("  {}\n", m.id));
                }
                if matches.len() > 10 {
                    buf.push_str(&format!("  … and {} more\n", matches.len() - 10));
                }
                self.log.push(Role::Error, buf);
            }
        }
    }

    fn report_models(&mut self, models: Vec<ModelEntry>) {
        self.models = models;
        if self.models.is_empty() {
            self.log.push(
                Role::Error,
                "Catalog is empty — add a provider key (`claude-companion keys add`) or run `claude-companion models --refresh`.",
            );
            return;
        }
        const SHOW: usize = 100;
        let mut buf = String::from("Catalog models:\n\n");
        for (i, m) in self.models.iter().take(SHOW).enumerate() {
            let mark = if m.id == self.model { ">" } else { " " };
            let provs: Vec<&str> = m.providers.keys().map(String::as_str).collect();
            buf.push_str(&format!(
                "  {mark} {:3}. {:<48} [{}]\n",
                i + 1,
                m.id,
                provs.join(", ")
            ));
        }
        if self.models.len() > SHOW {
            buf.push_str(&format!(
                "\n… and {} more — use /model <id> to match by name.\n",
                self.models.len() - SHOW
            ));
        }
        buf.push_str(&format!("\nTotal: {} models\n", self.models.len()));
        buf.push_str("/model N to switch by number, /model <id> by name.");
        self.log.push(Role::Assistant, buf);
    }

    fn handle_chat_result(&mut self, res: Result<Value, String>) {
        self.loading = false;
        match res {
            Err(e) => self.log.push(Role::Error, e),
            Ok(resp) => {
                if let Some(total) = resp.pointer("/usage/total_tokens").and_then(|t| t.as_i64()) {
                    self.tokens += total;
                }
                let Some(choice0) = resp.pointer("/choices/0").cloned() else {
                    self.log.push(Role::Error, "no choices returned");
                    return;
                };
                let Some(message) = choice0.get("message") else {
                    self.log.push(Role::Error, "no choices returned");
                    return;
                };
                let Ok(msg) = serde_json::from_value::<ChatMessage>(message.clone()) else {
                    self.log.push(Role::Error, "unparseable assistant message");
                    return;
                };
                self.messages.push(msg.clone());
                let text = content_text(msg.content.as_ref());
                if text.is_empty() {
                    self.log.push(Role::Assistant, "(empty response)");
                } else {
                    self.log.push(Role::Assistant, text);
                }
            }
        }
    }
}

impl TuiApp for App {
    fn draw(&mut self, frame: &mut ratatui::Frame) {
        let area = frame.area();
        let mut view = ChatView {
            log: &mut self.log,
            input: &self.input,
            loading: self.loading,
            spinner_frame: chat::spinner_frame(self.spinner_start.elapsed()),
            token_count: self.tokens,
            model_label: format!("claude-companion - {}", self.model),
            commands: COMMANDS,
            extra_lines: Vec::<Line<'static>>::new(),
            width: area.width,
        };
        chat::draw_chat(frame, &mut view);
    }

    fn handle(&mut self, ev: AppEvent) -> bool {
        match ev {
            AppEvent::Mouse(m) => {
                chat::handle_mouse(&mut self.log, &m);
            }
            AppEvent::Tick => {
                if let Some(rx) = &self.rx {
                    match rx.try_recv() {
                        Ok(msg) => {
                            self.rx = None;
                            match msg {
                                AsyncMsg::Chat(res) => self.handle_chat_result(res),
                                AsyncMsg::Models(models) => self.report_models(models),
                            }
                        }
                        Err(std::sync::mpsc::TryRecvError::Empty) => {}
                        Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                            self.rx = None;
                            self.loading = false;
                        }
                    }
                }
            }
            AppEvent::Key(k) => {
                if self.loading {
                    if let Some(name) = key_name(&k) {
                        if name == "esc" || name == "ctrl+c" {
                            return true;
                        }
                    }
                    return false;
                }
                if let Some(name) = key_name(&k) {
                    if self.waiting_prefix {
                        self.waiting_prefix = false;
                        match name.as_str() {
                            "q" => return true,
                            "?" => {
                                self.log.push(
                                    Role::Assistant,
                                    "Keys: enter to send · ctrl+x ? help · esc / ctrl+c quit",
                                );
                            }
                            _ => {}
                        }
                        return false;
                    }
                    match name.as_str() {
                        "esc" | "ctrl+c" => return true,
                        "ctrl+x" => self.waiting_prefix = true,
                        _ => {
                            if let Some(text) = self.input.handle_key(&k) {
                                if text.starts_with('/') {
                                    if self.handle_slash(&text) {
                                        return true;
                                    }
                                } else {
                                    self.append_user_message(&text);
                                    self.input.reset();
                                    self.send_to_api();
                                }
                            }
                        }
                    }
                }
            }
        }
        false
    }

    fn tick_interval(&self) -> Option<Duration> {
        Some(Duration::from_millis(80))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tui::AppEvent;
    use claude_companion_core::catalog::Catalog;
    use claude_companion_core::keys::Store;
    use claude_companion_core::router::Router;
    use claude_companion_core::server::AppState;
    use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
    use tokio::sync::RwLock;

    fn test_app() -> App {
        let dir = std::env::temp_dir().join(format!("ft-tui-{}", std::process::id()));
        let store = Store::load_from(&dir.join("keys.json")).unwrap();
        let catalog = Arc::new(Catalog::new());
        App {
            log: ChatLog::new(),
            input: ChatInput::new(),
            messages: Vec::new(),
            model: "test-model".into(),
            models: Vec::new(),
            loading: false,
            tokens: 0,
            rx: None,
            waiting_prefix: false,
            spinner_start: Instant::now(),
            state: AppState {
                catalog: catalog.clone(),
                router: Arc::new(Router::new(catalog)),
                store: Arc::new(RwLock::new(store)),
            },
        }
    }

    fn key_ev(code: KeyCode) -> AppEvent {
        AppEvent::Key(KeyEvent::new(code, KeyModifiers::NONE))
    }

    fn model_entry(id: &str, providers: &[&str]) -> ModelEntry {
        ModelEntry {
            id: id.into(),
            owned_by: None,
            context_length: None,
            providers: providers
                .iter()
                .map(|p| {
                    (
                        p.to_string(),
                        claude_companion_core::types::ProviderModelInfo {
                            key_label: None,
                            upstream_model: None,
                        },
                    )
                })
                .collect(),
        }
    }

    #[test]
    fn content_text_handles_string_and_parts() {
        assert_eq!(content_text(Some(&Value::String("plain".into()))), "plain");
        let parts = serde_json::json!([
            {"type": "text", "text": "first"},
            {"type": "image"},
            {"type": "text", "text": "second"}
        ]);
        assert_eq!(content_text(Some(&parts)), "first\nsecond");
        assert_eq!(content_text(None), "");
        assert_eq!(content_text(Some(&Value::Null)), "");
    }

    #[test]
    fn user_message_shape() {
        let m = user_message("hello");
        assert_eq!(m.role, "user");
        assert_eq!(m.content, Some(Value::String("hello".into())));
    }

    #[test]
    fn slash_help_and_unknown() {
        let mut app = test_app();
        assert!(!app.handle_slash("/help"));
        assert_eq!(app.log.len(), 1);
        let flat = &app.log.msgs[0].content;
        assert!(flat.contains("/models"));

        assert!(!app.handle_slash("/bogus"));
        assert!(app.log.msgs[1].content.contains("Unknown command"));
    }

    #[test]
    fn slash_exit_returns_true() {
        let mut app = test_app();
        assert!(app.handle_slash("/exit"));
    }

    #[test]
    fn slash_model_without_args_shows_usage() {
        let mut app = test_app();
        app.handle_slash("/model");
        assert!(app.log.msgs[0].content.contains("Usage: /model"));
    }

    #[test]
    fn model_arg_numeric_and_name_matching() {
        let mut app = test_app();
        app.models = vec![
            model_entry("alpha-model", &["groq"]),
            model_entry("beta-flash", &["google"]),
        ];
        // Numeric selection.
        app.handle_model_arg("2");
        assert_eq!(app.model, "beta-flash");
        assert!(app.messages.is_empty());

        // Out-of-range number.
        app.handle_model_arg("9");
        assert!(app.log.msgs.last().unwrap().content.contains("No model #9"));

        // Exact id match (case-insensitive).
        app.handle_model_arg("ALPHA-MODEL");
        assert_eq!(app.model, "alpha-model");

        // Unique substring.
        app.handle_model_arg("flash");
        assert_eq!(app.model, "beta-flash");

        // No match.
        app.handle_model_arg("zzz");
        assert!(app
            .log
            .msgs
            .last()
            .unwrap()
            .content
            .contains("No model matching"));
    }

    #[test]
    fn switch_model_same_and_different() {
        let mut app = test_app();
        app.model = "m1".into();
        app.switch_model("m1".into());
        assert!(app.log.msgs[0].content.contains("Already using"));

        app.messages.push(user_message("old"));
        app.switch_model("m2".into());
        assert_eq!(app.model, "m2");
        assert!(app.messages.is_empty());
        assert!(app.log.msgs[1].content.contains("Switched to"));
    }

    #[test]
    fn report_models_empty_and_populated() {
        let mut app = test_app();
        app.report_models(vec![]);
        assert!(app.log.msgs[0].content.contains("Catalog is empty"));

        app.report_models(vec![
            model_entry("m1", &["groq"]),
            model_entry("m2", &["google", "groq"]),
        ]);
        let text = &app.log.msgs[1].content;
        assert!(text.contains("Catalog models"));
        assert!(text.contains("m1"));
        assert!(text.contains("Total: 2 models"));
    }

    #[test]
    fn handle_chat_result_success_and_errors() {
        let mut app = test_app();
        // Error string.
        app.handle_chat_result(Err("boom".into()));
        assert_eq!(app.log.msgs[0].role, Role::Error);
        assert!(!app.loading);

        // Successful reply with usage + message.
        let resp = serde_json::json!({
            "usage": {"total_tokens": 42},
            "choices": [{"message": {"role": "assistant", "content": "hi there"}}]
        });
        app.handle_chat_result(Ok(resp));
        assert_eq!(app.tokens, 42);
        assert_eq!(app.messages.len(), 1);
        assert_eq!(app.messages[0].role, "assistant");
        assert!(app.log.msgs[1].content.contains("hi there"));
    }

    #[test]
    fn handle_chat_result_malformed_responses() {
        let mut app = test_app();
        // No choices.
        app.handle_chat_result(Ok(serde_json::json!({"usage": {}})));
        assert!(app.log.msgs[0].content.contains("no choices"));

        // Choices but no message.
        app.handle_chat_result(Ok(serde_json::json!({"choices": [{}]})));
        assert!(app.log.msgs[1].content.contains("no choices"));

        // Message fails ChatMessage deserialization (role missing).
        app.handle_chat_result(Ok(serde_json::json!({
            "choices": [{"message": {"content": "x"}}]
        })));
        assert!(app.log.msgs[2].content.contains("unparseable"));
    }

    #[tokio::test]
    async fn handle_key_esc_and_ctrl_c_quit() {
        let mut app = test_app();
        assert!(app.handle(key_ev(KeyCode::Esc)));

        let mut app = test_app();
        let ctrl_c = AppEvent::Key(KeyEvent::new(KeyCode::Char('c'), KeyModifiers::CONTROL));
        assert!(app.handle(ctrl_c));
    }

    #[tokio::test]
    async fn handle_key_ctrl_x_prefix_quit() {
        let mut app = test_app();
        let ctrl_x = AppEvent::Key(KeyEvent::new(KeyCode::Char('x'), KeyModifiers::CONTROL));
        assert!(!app.handle(ctrl_x));
        assert!(app.waiting_prefix);
        // 'q' after the prefix quits.
        assert!(app.handle(key_ev(KeyCode::Char('q'))));
    }

    #[tokio::test]
    async fn handle_key_slash_command_does_not_send() {
        let mut app = test_app();
        // Type "/help" then Enter — routed to handle_slash, no API call.
        for c in "/help".chars() {
            assert!(!app.handle(key_ev(KeyCode::Char(c))));
        }
        assert!(!app.handle(key_ev(KeyCode::Enter)));
        assert!(app.rx.is_none());
        assert!(!app.loading);
        assert!(app.log.msgs[0].content.contains("/models"));
    }

    #[tokio::test]
    async fn tick_drains_rx_channel() {
        let mut app = test_app();
        // Simulate a pending chat result.
        let (tx, rx) = std::sync::mpsc::channel();
        tx.send(crate::tui::app::AsyncMsg::Chat(Err("late".into())))
            .unwrap();
        app.rx = Some(rx);
        app.loading = true;
        assert!(!app.handle(AppEvent::Tick));
        assert!(!app.loading);
        assert!(app.log.msgs[0].content.contains("late"));
        assert!(app.rx.is_none());
    }

    #[tokio::test]
    async fn tick_disconnected_channel_clears_loading() {
        let mut app = test_app();
        let (tx, rx) = std::sync::mpsc::channel::<AsyncMsg>();
        drop(tx);
        app.rx = Some(rx);
        app.loading = true;
        assert!(!app.handle(AppEvent::Tick));
        assert!(!app.loading);
        assert!(app.rx.is_none());
    }

    #[test]
    fn draw_renders_frame_without_panic() {
        use ratatui::backend::TestBackend;
        use ratatui::Terminal;

        let mut app = test_app();
        app.log.push(Role::User, "draw me");
        app.tokens = 7;
        let mut terminal = Terminal::new(TestBackend::new(90, 30)).unwrap();
        terminal.draw(|f| app.draw(f)).unwrap();
        let flat: String = terminal
            .backend()
            .buffer()
            .content()
            .iter()
            .map(|c| c.symbol())
            .collect();
        assert!(flat.contains("draw me"));
        assert!(flat.contains("7 tokens"));
    }

    #[test]
    fn mouse_scroll_updates_log() {
        let mut app = test_app();
        app.log.push(Role::User, "scrollable");
        let ev = AppEvent::Mouse(crossterm::event::MouseEvent {
            kind: crossterm::event::MouseEventKind::ScrollUp,
            column: 0,
            row: 0,
            modifiers: KeyModifiers::NONE,
        });
        assert!(!app.handle(ev));
        assert_eq!(app.log.scroll, 3);
    }

    #[tokio::test]
    async fn tick_with_no_rx_is_noop() {
        let mut app = test_app();
        assert!(!app.handle(AppEvent::Tick));
        assert!(!app.loading);
    }

    #[tokio::test]
    async fn sending_message_routes_through_router() {
        let mut app = test_app();
        // Type a plain message and submit — send_to_api spawns the router
        // call; empty catalog -> ModelNotFound comes back as a chat error.
        for c in "hi".chars() {
            app.handle(key_ev(KeyCode::Char(c)));
        }
        assert!(!app.handle(key_ev(KeyCode::Enter)));
        assert!(app.loading);
        assert!(!app.messages.is_empty());

        // Drain the channel: yield until the spawned task delivers.
        for _ in 0..200 {
            tokio::task::yield_now().await;
            app.handle(AppEvent::Tick);
            if app.rx.is_none() {
                break;
            }
        }
        assert!(!app.loading);
        assert!(app.rx.is_none());
        let last = app.log.msgs.last().unwrap();
        assert_eq!(last.role, Role::Error);
        assert!(last.content.contains("not served"));
    }

    #[tokio::test]
    async fn slash_models_fetches_and_reports_catalog() {
        let mut app = test_app();
        assert!(!app.handle_slash("/models"));
        assert!(!app.loading); // fetch_models doesn't set loading
        for _ in 0..200 {
            tokio::task::yield_now().await;
            app.handle(AppEvent::Tick);
            if app.rx.is_none() {
                break;
            }
        }
        // Empty catalog -> error message, models list stays empty.
        assert!(app.models.is_empty());
        assert!(app
            .log
            .msgs
            .last()
            .unwrap()
            .content
            .contains("Catalog is empty"));
    }

    #[tokio::test]
    async fn slash_new_and_undo_manage_history() {
        let mut app = test_app();
        app.messages.push(user_message("one"));
        app.messages.push(user_message("two"));
        app.log.push(Role::User, "one");
        app.log.push(Role::Assistant, "reply");
        app.log.push(Role::User, "two");

        app.handle_slash("/undo");
        // Truncates messages at the last user message and drops the last
        // two display entries (one exchange).
        assert_eq!(app.messages.len(), 1);
        assert_eq!(app.log.len(), 1);

        app.handle_slash("/new");
        assert!(app.messages.is_empty());
        assert_eq!(app.log.len(), 0);
    }
}
