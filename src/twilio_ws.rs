use crate::{kai, AppState};
use axum::extract::ws::{Message, WebSocket};
use futures_util::{SinkExt, StreamExt};
use serde_json::{json, Value};
use std::sync::Arc;

pub async fn handle_socket(socket: WebSocket, state: Arc<AppState>) {
    let (mut sink, mut stream) = socket.split();
    let mut rival = kai::RivalState::default();
    let mut history: Vec<Value> = Vec::new();
    let mut call_sid = String::new();

    while let Some(Ok(msg)) = stream.next().await {
        let text = match msg {
            Message::Text(t) => t.to_string(),
            Message::Close(_) => break,
            _ => continue,
        };

        let payload: Value = match serde_json::from_str(&text) {
            Ok(v) => v,
            Err(_) => continue,
        };

        match payload.get("type").and_then(|t| t.as_str()) {
            Some("setup") => {
                call_sid = payload
                    .get("callSid")
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .to_string();
                tracing::info!(%call_sid, "ConversationRelay setup");
            }
            Some("prompt") => {
                let prompt = payload
                    .get("voicePrompt")
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .trim();
                if prompt.is_empty() {
                    continue;
                }
                tracing::info!(%call_sid, prompt, "prompt");
                let answer = kai::reply(&state, &mut rival, &mut history, prompt)
                    .await
                    .unwrap_or_else(|_| "Say that again.".into());
                let _ = sink
                    .send(Message::Text(
                        json!({
                            "type": "text",
                            "token": answer,
                            "last": true,
                            "interruptible": true
                        })
                        .to_string()
                        .into(),
                    ))
                    .await;
            }
            Some("interrupt") => {
                tracing::info!(%call_sid, "interrupt");
            }
            Some("error") => {
                tracing::warn!(%call_sid, ?payload, "relay error");
            }
            _ => {}
        }
    }
}
