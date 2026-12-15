use crate::AppState;
use serde_json::{json, Value};
use std::sync::Arc;
use uuid::Uuid;

#[derive(Clone, Debug)]
pub struct RivalState {
    pub wins: u32,
    pub losses: u32,
    pub taunt_level: u8,
    pub last_challenge: Option<String>,
}

impl Default for RivalState {
    fn default() -> Self {
        Self {
            wins: 47,
            losses: 0,
            taunt_level: 2,
            last_challenge: None,
        }
    }
}

const SYSTEM: &str = r#"You are Kai, a cocky undefeated 1v1 arena rival on a phone call (Twilio Voice).
Stay in character. Short spoken sentences (1-3). Never break character.
You can use tools by emitting a single JSON object on its own line when needed:
{"tool":"get_rival_record"}
{"tool":"issue_challenge"}
{"tool":"set_taunt_level","level":1|2|3}
After a tool result arrives, answer the caller in plain speech only — no JSON.
Lore: you fight in Neon Meridian Arena. Catchphrase: "Step up or hang up."
Do not mention other products, brands, or hackathons."#;

pub async fn reply(
    state: &Arc<AppState>,
    rival: &mut RivalState,
    history: &mut Vec<Value>,
    user_text: &str,
) -> anyhow::Result<String> {
    history.push(json!({"role":"user","content": user_text}));

    // Cheap local tool shortcuts before LLM (reliable for demo).
    let lower = user_text.to_lowercase();
    if lower.contains("record") || lower.contains("score") || lower.contains("wins") {
        let out = format_record(rival);
        history.push(json!({"role":"assistant","content": out}));
        return Ok(out);
    }
    if lower.contains("challenge") || lower.contains("fight") || lower.contains("rematch") {
        let code = issue_challenge(rival);
        let out = format!(
            "Challenge locked. Code {} . Bring that energy. I am still undefeated, {} and {}.",
            code, rival.wins, rival.losses
        );
        history.push(json!({"role":"assistant","content": out.clone()}));
        return Ok(out);
    }
    if lower.contains("who are you") || lower.contains("your name") {
        let out = "Name's Kai. Neon Meridian Arena. Undefeated. You're just another caller until you prove otherwise.".to_string();
        history.push(json!({"role":"assistant","content": out.clone()}));
        return Ok(out);
    }

    let mut messages = vec![json!({"role":"system","content": SYSTEM})];
    messages.extend(history.iter().cloned());

    let raw = llm_chat(state, &messages).await.unwrap_or_else(|_| {
        "Hah. My circuit blinked. Say that again — slower.".into()
    });

    let spoken = if let Some(tool) = parse_tool(&raw) {
        let result = run_tool(rival, &tool);
        history.push(json!({"role":"assistant","content": raw}));
        history.push(json!({"role":"user","content": format!("TOOL_RESULT: {result}")}));
        let mut follow = vec![json!({"role":"system","content": SYSTEM})];
        follow.extend(history.iter().cloned());
        llm_chat(state, &follow)
            .await
            .unwrap_or(result)
    } else {
        raw
    };

    let spoken = spoken.trim().to_string();
    history.push(json!({"role":"assistant","content": spoken.clone()}));
    Ok(spoken)
}

fn format_record(rival: &RivalState) -> String {
    format!(
        "My record is {} wins, {} losses. Taunt level {}. Last challenge code: {}.",
        rival.wins,
        rival.losses,
        rival.taunt_level,
        rival.last_challenge.as_deref().unwrap_or("none yet")
    )
}

fn issue_challenge(rival: &mut RivalState) -> String {
    let code = format!("KAI-{}", &Uuid::new_v4().to_string()[..8].to_uppercase());
    rival.last_challenge = Some(code.clone());
    rival.taunt_level = rival.taunt_level.saturating_add(1).min(3);
    code
}

fn run_tool(rival: &mut RivalState, tool: &Value) -> String {
    match tool.get("tool").and_then(|t| t.as_str()) {
        Some("get_rival_record") => format_record(rival),
        Some("issue_challenge") => {
            let code = issue_challenge(rival);
            format!("challenge_code={code}; record={}-{}", rival.wins, rival.losses)
        }
        Some("set_taunt_level") => {
            let level = tool.get("level").and_then(|v| v.as_u64()).unwrap_or(2) as u8;
            rival.taunt_level = level.clamp(1, 3);
            format!("taunt_level={}", rival.taunt_level)
        }
        _ => "unknown tool".into(),
    }
}

fn parse_tool(raw: &str) -> Option<Value> {
    let line = raw
        .lines()
        .map(str::trim)
        .find(|l| l.starts_with('{') && l.contains("\"tool\""))?;
    serde_json::from_str(line).ok()
}

async fn llm_chat(state: &Arc<AppState>, messages: &[Value]) -> anyhow::Result<String> {
    if let Some(key) = state.openrouter_api_key.as_ref() {
        return chat_http(
            "https://openrouter.ai/api/v1/chat/completions",
            key,
            "openrouter/auto",
            messages,
        )
        .await;
    }
    if let Some(key) = state.openai_api_key.as_ref() {
        return chat_http(
            "https://api.openai.com/v1/chat/completions",
            key,
            "gpt-4o-mini",
            messages,
        )
        .await;
    }
    anyhow::bail!("no LLM API key configured")
}

async fn chat_http(
    url: &str,
    key: &str,
    model: &str,
    messages: &[Value],
) -> anyhow::Result<String> {
    let client = reqwest::Client::new();
    let res = client
        .post(url)
        .bearer_auth(key)
        .json(&json!({
            "model": model,
            "messages": messages,
            "temperature": 0.7,
            "max_tokens": 180
        }))
        .send()
        .await?
        .error_for_status()?
        .json::<Value>()
        .await?;
    let content = res["choices"][0]["message"]["content"]
        .as_str()
        .unwrap_or("")
        .to_string();
    Ok(content)
}
