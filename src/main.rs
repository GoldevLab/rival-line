mod kai;
mod twilio_ws;

use axum::{
    extract::{
        ws::WebSocketUpgrade,
        State,
    },
    http::StatusCode,
    response::{Html, IntoResponse, Response},
    routing::get,
    Router,
};
use std::{net::SocketAddr, sync::Arc};
use tower_http::{
    services::{ServeDir, ServeFile},
    trace::TraceLayer,
};
use tracing_subscriber::EnvFilter;

#[derive(Clone)]
pub struct AppState {
    pub public_base: String,
    pub openrouter_api_key: Option<String>,
    pub openai_api_key: Option<String>,
    pub welcome: String,
}

#[tokio::main]
async fn main() {
    dotenvy::dotenv().ok();
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::from_default_env().add_directive("info".parse().unwrap()))
        .init();

    let public_base = std::env::var("PUBLIC_BASE_URL")
        .unwrap_or_else(|_| "http://localhost:8080".into())
        .trim_end_matches('/')
        .to_string();

    let state = Arc::new(AppState {
        public_base: public_base.clone(),
        openrouter_api_key: std::env::var("OPENROUTER_API_KEY").ok(),
        openai_api_key: std::env::var("OPENAI_API_KEY").ok(),
        welcome: std::env::var("WELCOME_GREETING").unwrap_or_else(|_| {
            "You're on Rival Line. I'm Kai — undefeated in this arena. Speak if you dare."
                .into()
        }),
    });

    let app = Router::new()
        .route("/healthz", get(|| async { "ok" }))
        .route("/twiml", get(twiml).post(twiml))
        .route("/ws", get(ws_upgrade))
        .nest_service("/companion", ServeDir::new("companion"))
        .route("/", get(index))
        .fallback_service(ServeFile::new("companion/index.html"))
        .layer(TraceLayer::new_for_http())
        .with_state(state);

    let port: u16 = std::env::var("PORT")
        .ok()
        .and_then(|p| p.parse().ok())
        .unwrap_or(8080);
    let addr = SocketAddr::from(([0, 0, 0, 0], port));
    tracing::info!("Rival Line listening on {addr} (public_base={public_base})");
    let listener = tokio::net::TcpListener::bind(addr).await.expect("bind");
    axum::serve(listener, app).await.expect("serve");
}

async fn index() -> Html<&'static str> {
    Html(include_str!("../companion/index.html"))
}

async fn twiml(State(state): State<Arc<AppState>>) -> Response {
    let ws = state.public_base.replace("https://", "wss://").replace("http://", "ws://");
    let ws_url = format!("{ws}/ws");
    let greeting = xml_escape(&state.welcome);
    let body = format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<Response>
  <Connect>
    <ConversationRelay url="{ws_url}" welcomeGreeting="{greeting}" language="en-US" ttsProvider="Google" voice="en-US-Journey-F" />
  </Connect>
</Response>"#
    );
    (
        StatusCode::OK,
        [("Content-Type", "text/xml; charset=utf-8")],
        body,
    )
        .into_response()
}

async fn ws_upgrade(ws: WebSocketUpgrade, State(state): State<Arc<AppState>>) -> impl IntoResponse {
    ws.on_upgrade(move |socket| twilio_ws::handle_socket(socket, state))
}

fn xml_escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&apos;")
}
