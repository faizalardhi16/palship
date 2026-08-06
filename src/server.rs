//! Server — axum HTTP server: webhook, dashboard, WebSocket, API.

use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use axum::{
    extract::{
        ws::{Message, WebSocket, WebSocketUpgrade},
        State,
    },
    http::StatusCode,
    response::{Html, IntoResponse},
    routing::{get, post},
    Json, Router,
};
use tokio::sync::broadcast;

use crate::config::PipelineConfig;
use crate::runner;
use crate::store::Store;

pub struct AppState {
    pub dir: PathBuf,
    pub cfg: PipelineConfig,
    pub store: Arc<Mutex<Store>>,
    pub broadcast: Arc<Broadcast>,
}

#[derive(Clone)]
pub struct Broadcast {
    tx: broadcast::Sender<String>,
}

impl Broadcast {
    pub fn new() -> Self {
        let (tx, _) = broadcast::channel(256);
        Broadcast { tx }
    }
    pub fn send(&self, v: serde_json::Value) {
        let _ = self.tx.send(v.to_string());
    }
    pub fn subscribe(&self) -> broadcast::Receiver<String> {
        self.tx.subscribe()
    }
}

pub async fn run(
    dir: PathBuf,
    cfg: PipelineConfig,
    webhook_port: u16,
    dashboard_port: u16,
) -> anyhow::Result<()> {
    let store = Arc::new(Mutex::new(Store::open(&dir)?));
    let broadcast = Arc::new(Broadcast::new());

    let state = Arc::new(AppState {
        dir,
        cfg,
        store: store.clone(),
        broadcast: broadcast.clone(),
    });

    let app = Router::new()
        .route("/", get(dashboard))
        .route("/api/builds", get(list_builds))
        .route("/api/builds/:id", get(build_detail))
        .route("/api/run", post(trigger_manual))
        .route("/webhook", post(webhook))
        .route("/ws", get(ws_handler))
        .with_state(state.clone());

    let listener = tokio::net::TcpListener::bind(("0.0.0.0", dashboard_port)).await?;
    log::info!("🚀 Server running at http://0.0.0.0:{}", dashboard_port);
    axum::serve(listener, app).await?;
    Ok(())
}

// ── Handlers ─────────────────────────────────────────────────────

async fn dashboard() -> impl IntoResponse {
    Html(crate::dashboard::HTML)
}

async fn list_builds(State(state): State<Arc<AppState>>) -> impl IntoResponse {
    let store = state.store.lock().unwrap();
    match store.list_builds(30) {
        Ok(b) => Json(b).into_response(),
        Err(e) => (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()).into_response(),
    }
}

async fn build_detail(State(state): State<Arc<AppState>>, axum::extract::Path(id): axum::extract::Path<i64>) -> impl IntoResponse {
    let store = state.store.lock().unwrap();
    let stages = store.list_stages(id).unwrap_or_default();
    let mut stages_json = Vec::new();
    for s in &stages {
        let logs = store.list_logs(s.id).unwrap_or_default();
        stages_json.push(serde_json::json!({
            "id": s.id,
            "name": s.name,
            "status": s.status,
            "started": s.started,
            "finished": s.finished,
            "duration_ms": s.duration_ms,
            "logs": logs,
        }));
    }
    let (pipeline, trigger, branch) = store
        .build_meta(id)
        .map(|(p, t, b)| (p, t, b))
        .unwrap_or((String::new(), String::new(), None));
    Json(serde_json::json!({
        "build_id": id,
        "pipeline": pipeline,
        "trigger": trigger,
        "branch": branch,
        "stages": stages_json,
    }))
}

async fn trigger_manual(State(state): State<Arc<AppState>>) -> impl IntoResponse {
    let dir = state.dir.clone();
    let cfg = state.cfg.clone();
    let broadcast = state.broadcast.clone();
    let store = state.store.clone();

    tokio::spawn(async move {
        let _ = runner::run_pipeline(&dir, cfg, "manual", None, Some(broadcast), Some(store)).await;
    });

    Json(serde_json::json!({ "ok": true, "message": "Pipeline triggered" }))
}

async fn webhook(State(state): State<Arc<AppState>>, body: String) -> impl IntoResponse {
    // Parse GitHub webhook payload
    let parsed: serde_json::Value = match serde_json::from_str(&body) {
        Ok(v) => v,
        Err(_) => return (StatusCode::BAD_REQUEST, "Invalid JSON").into_response(),
    };

    let event = parsed["ref"].as_str().unwrap_or("");
    let repo = parsed["repository"]["full_name"].as_str().unwrap_or("");
    let branch = event.rsplit('/').next().map(|s| s.to_string());

    // Only trigger on matching repo + branch
    if let Some(expected) = &state.cfg.repo {
        if !repo.contains(expected.as_str()) {
            log::info!("⏭️  Webhook ignored — repo mismatch: {repo} != {expected}");
            return Json(serde_json::json!({ "ok": true, "ignored": "repo mismatch" })).into_response();
        }
    }
    if let Some(expected) = &state.cfg.branch {
        let branch_name = branch.as_deref().unwrap_or("");
        if branch_name != expected {
            log::info!("⏭️  Webhook ignored — branch mismatch: {branch_name} != {expected}");
            return Json(serde_json::json!({ "ok": true, "ignored": "branch mismatch" })).into_response();
        }
    }

    log::info!("🔔 Webhook received: {repo} @ {event} (branch: {})", branch.as_deref().unwrap_or("?"));
    let dir = state.dir.clone();
    let cfg = state.cfg.clone();
    let broadcast = state.broadcast.clone();
    let store = state.store.clone();

    tokio::spawn(async move {
        let _ = runner::run_pipeline(&dir, cfg, "webhook", branch, Some(broadcast), Some(store)).await;
    });

    Json(serde_json::json!({ "ok": true, "message": "Pipeline triggered" })).into_response()
}

async fn ws_handler(State(state): State<Arc<AppState>>, ws: WebSocketUpgrade) -> impl IntoResponse {
    let broadcast = state.broadcast.clone();
    ws.on_upgrade(move |socket| handle_ws(socket, broadcast))
}

async fn handle_ws(mut socket: WebSocket, broadcast: Arc<Broadcast>) {
    let mut rx = broadcast.subscribe();
    loop {
        match rx.recv().await {
            Ok(msg) => {
                if socket.send(Message::Text(msg)).await.is_err() {
                    break;
                }
            }
            Err(_) => break,
        }
    }
}
