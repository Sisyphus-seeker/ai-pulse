use crate::models::IncomingEvent;
use crate::state::SharedState;
use axum::extract::{Query, State};
use axum::routing::{get, post};
use axum::{Json, Router};
use chrono::Utc;
use serde::Deserialize;
use serde_json::{json, Value};
use std::net::SocketAddr;
use tauri::AppHandle;
use tower_http::cors::CorsLayer;

#[derive(Clone)]
struct HttpCtx {
    app: AppHandle,
    state: SharedState,
}

async fn health(State(ctx): State<HttpCtx>) -> Json<Value> {
    Json(json!({
        "ok": true,
        "service": "ai-pulse",
        "version": "0.4.0",
        "port": ctx.state.port()
    }))
}

async fn get_state(State(ctx): State<HttpCtx>) -> Json<Value> {
    Json(serde_json::to_value(ctx.state.snapshot()).unwrap_or_default())
}

#[derive(Deserialize)]
struct OutboxQuery {
    tool: String,
}

async fn get_outbox(State(ctx): State<HttpCtx>, Query(q): Query<OutboxQuery>) -> Json<Value> {
    let items = ctx.state.drain_outbox(&q.tool);
    Json(json!({ "ok": true, "items": items }))
}

async fn post_event(
    State(ctx): State<HttpCtx>,
    Json(payload): Json<IncomingEvent>,
) -> Json<Value> {
    let snap = ctx.state.ingest_event(&ctx.app, payload);
    Json(json!({
        "ok": true,
        "overall_status": snap.overall_status,
        "active_sessions": snap.sessions.len()
    }))
}

fn write_runtime_info(port: u16) {
    if let Some(cfg) = dirs::config_dir() {
        let dir = cfg.join("ai-pulse");
        let _ = std::fs::create_dir_all(&dir);
        let payload = json!({
            "port": port,
            "pid": std::process::id(),
            "started_at": Utc::now().timestamp_millis()
        });
        let _ = std::fs::write(dir.join("runtime.json"), payload.to_string());
    }
}

pub fn spawn_server(app: AppHandle, state: SharedState) {
    let preferred = state.port();
    tauri::async_runtime::spawn(async move {
        let mut bound_listener = None;
        let mut active_port = preferred;

        for offset in 0..16u16 {
            let candidate = preferred.saturating_add(offset);
            let addr = SocketAddr::from(([127, 0, 0, 1], candidate));
            if let Ok(listener) = tokio::net::TcpListener::bind(addr).await {
                active_port = candidate;
                bound_listener = Some(listener);
                break;
            }
        }

        let Some(listener) = bound_listener else {
            state.set_server_status(&app, preferred, false);
            return;
        };

        write_runtime_info(active_port);
        state.set_server_status(&app, active_port, true);

        let ctx = HttpCtx { app, state };
        let router = Router::new()
            .route("/api/health", get(health))
            .route("/api/event", post(post_event))
            .route("/api/state", get(get_state))
            .route("/api/outbox", get(get_outbox))
            .layer(CorsLayer::permissive())
            .with_state(ctx);

        let _ = axum::serve(listener, router).await;
    });
}
