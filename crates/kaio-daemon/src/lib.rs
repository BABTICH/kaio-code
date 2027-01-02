use std::net::{IpAddr, Ipv4Addr, SocketAddr};
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Instant;

use axum::extract::ws::{Message, WebSocket, WebSocketUpgrade};
use axum::extract::{Request, State};
use axum::http::{HeaderValue, Method, StatusCode, header};
use axum::middleware::{self, Next};
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use axum::{Json, Router};
use kaio_adapters::{AdapterDescriptor, builtin_descriptors};
use kaio_memory::{MemoryError, MemoryStore};
use serde::Serialize;
use thiserror::Error;
use tokio::net::TcpListener;
use tower_http::cors::{AllowOrigin, CorsLayer};
use tower_http::trace::TraceLayer;
use tracing::info;

pub const DEFAULT_PORT: u16 = 47831;

#[derive(Debug, Error)]
pub enum DaemonError {
    #[error("daemon must bind strictly to a loopback address, got {0}")]
    NonLoopbackHost(IpAddr),
    #[error("auth token must not be empty")]
    EmptyAuthToken,
    #[error("invalid allowed origin '{0}': {1}")]
    InvalidOrigin(String, String),
    #[error("memory store error: {0}")]
    Memory(#[from] MemoryError),
    #[error("background task failed: {0}")]
    Join(#[from] tokio::task::JoinError),
    #[error("io error: {0}")]
    Io(#[from] std::io::Error),
}

#[derive(Debug, Clone)]
pub struct DaemonConfig {
    pub host: IpAddr,
    pub port: u16,
    pub db_path: PathBuf,
    pub auth_token: String,
    pub allowed_origins: Vec<String>,
}

impl Default for DaemonConfig {
    fn default() -> Self {
        Self {
            host: IpAddr::V4(Ipv4Addr::LOCALHOST),
            port: DEFAULT_PORT,
            db_path: PathBuf::from("kaio-code.db"),
            auth_token: String::new(),
            allowed_origins: default_allowed_origins(),
        }
    }
}

pub fn default_allowed_origins() -> Vec<String> {
    vec![
        "http://127.0.0.1:1420".to_owned(),
        "http://localhost:1420".to_owned(),
        "tauri://localhost".to_owned(),
        "http://tauri.localhost".to_owned(),
    ]
}

pub struct DaemonState {
    auth_token: String,
    pub db_path: PathBuf,
    pub started_at: Instant,
    allowed_origins: Vec<HeaderValue>,
}

impl DaemonState {
    pub fn new(
        auth_token: String,
        db_path: PathBuf,
        allowed_origins: &[String],
    ) -> Result<Self, DaemonError> {
        if auth_token.is_empty() {
            return Err(DaemonError::EmptyAuthToken);
        }
        let parsed_origins = allowed_origins
            .iter()
            .map(|origin| {
                HeaderValue::from_str(origin)
                    .map_err(|err| DaemonError::InvalidOrigin(origin.clone(), err.to_string()))
            })
            .collect::<Result<Vec<_>, _>>()?;

        Ok(Self {
            auth_token,
            db_path,
            started_at: Instant::now(),
            allowed_origins: parsed_origins,
        })
    }

    fn verify_bearer_token(&self, request: &Request) -> bool {
        let Some(value) = request
            .headers()
            .get(header::AUTHORIZATION)
            .and_then(|v| v.to_str().ok())
        else {
            return false;
        };
        let Some(provided) = value.strip_prefix("Bearer ") else {
            return false;
        };
        constant_time_eq(provided.as_bytes(), self.auth_token.as_bytes())
    }
}

fn constant_time_eq(a: &[u8], b: &[u8]) -> bool {
    let max_len = a.len().max(b.len());
    let mut diff = a.len() ^ b.len();
    for i in 0..max_len {
        let lhs = a.get(i).copied().unwrap_or(0);
        let rhs = b.get(i).copied().unwrap_or(0);
        diff |= usize::from(lhs ^ rhs);
    }
    diff == 0
}

#[derive(Debug, Serialize)]
struct HealthResponse {
    status: &'static str,
    version: &'static str,
}

#[derive(Debug, Serialize)]
struct StatusResponse {
    status: &'static str,
    version: &'static str,
    uptime_secs: u64,
    adapters: Vec<AdapterDescriptor>,
}

async fn health_handler() -> Json<HealthResponse> {
    Json(HealthResponse {
        status: "ok",
        version: env!("CARGO_PKG_VERSION"),
    })
}

async fn status_handler(State(state): State<Arc<DaemonState>>) -> Json<StatusResponse> {
    Json(StatusResponse {
        status: "ready",
        version: env!("CARGO_PKG_VERSION"),
        uptime_secs: state.started_at.elapsed().as_secs(),
        adapters: builtin_descriptors(),
    })
}

async fn events_ws_handler(ws: WebSocketUpgrade) -> impl IntoResponse {
    ws.on_upgrade(handle_events_socket)
}

async fn handle_events_socket(mut socket: WebSocket) {
    let ready = serde_json::json!({
        "type": "daemon_ready",
        "version": env!("CARGO_PKG_VERSION"),
    });
    if socket
        .send(Message::Text(ready.to_string().into()))
        .await
        .is_err()
    {
        return;
    }
    while let Some(Ok(message)) = socket.recv().await {
        if matches!(message, Message::Close(_)) {
            break;
        }
    }
}

async fn authorize_local_client(
    State(state): State<Arc<DaemonState>>,
    request: Request,
    next: Next,
) -> Response {
    let mut origins = request.headers().get_all(header::ORIGIN).iter();
    if let Some(origin) = origins.next()
        && (!state.allowed_origins.contains(origin) || origins.next().is_some())
    {
        return (
            StatusCode::FORBIDDEN,
            Json(serde_json::json!({ "error": "origin_not_allowed" })),
        )
            .into_response();
    }

    if state.verify_bearer_token(&request) {
        next.run(request).await
    } else {
        (
            StatusCode::UNAUTHORIZED,
            Json(serde_json::json!({ "error": "unauthorized" })),
        )
            .into_response()
    }
}

pub fn build_router(state: Arc<DaemonState>) -> Router {
    let cors = CorsLayer::new()
        .allow_origin(AllowOrigin::list(state.allowed_origins.clone()))
        .allow_methods([Method::GET, Method::POST, Method::DELETE, Method::OPTIONS])
        .allow_headers([header::AUTHORIZATION, header::CONTENT_TYPE]);

    let v1 = Router::new()
        .route("/status", get(status_handler))
        .route("/events", get(events_ws_handler))
        .route_layer(middleware::from_fn_with_state(
            Arc::clone(&state),
            authorize_local_client,
        ));

    Router::new()
        .route("/health", get(health_handler))
        .nest("/v1", v1)
        .layer(cors)
        .layer(TraceLayer::new_for_http())
        .with_state(state)
}

pub async fn run_server(config: DaemonConfig) -> Result<(), DaemonError> {
    if !config.host.is_loopback() {
        return Err(DaemonError::NonLoopbackHost(config.host));
    }

    let db_path = config.db_path.clone();
    tokio::task::spawn_blocking(move || MemoryStore::open(&db_path).map(|_| ())).await??;

    let state = Arc::new(DaemonState::new(
        config.auth_token,
        config.db_path,
        &config.allowed_origins,
    )?);
    let app = build_router(state);

    let addr = SocketAddr::new(config.host, config.port);
    let listener = TcpListener::bind(addr).await?;
    let bound_addr = listener.local_addr()?;
    info!(address = %bound_addr, "kaio-daemon listening on loopback");

    axum::serve(listener, app)
        .with_graceful_shutdown(shutdown_signal())
        .await?;
    Ok(())
}

async fn shutdown_signal() {
    let _ = tokio::signal::ctrl_c().await;
    info!("kaio-daemon shutting down");
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::body::{Body, to_bytes};
    use tower::ServiceExt;

    fn test_state() -> Arc<DaemonState> {
        Arc::new(
            DaemonState::new(
                "test-secret-token".to_owned(),
                PathBuf::from("test-kaio.db"),
                &default_allowed_origins(),
            )
            .expect("build test state"),
        )
    }

    #[tokio::test]
    async fn health_returns_ok_without_auth() {
        let app = build_router(test_state());
        let response = app
            .oneshot(
                Request::builder()
                    .uri("/health")
                    .body(Body::empty())
                    .expect("build request"),
            )
            .await
            .expect("send request");

        assert_eq!(response.status(), StatusCode::OK);
        let body = to_bytes(response.into_body(), usize::MAX)
            .await
            .expect("read body");
        let json: serde_json::Value = serde_json::from_slice(&body).expect("parse json");
        assert_eq!(json["status"], "ok");
    }

    #[tokio::test]
    async fn status_requires_bearer_auth_and_returns_adapters() {
        let state = test_state();

        let unauthorized = build_router(Arc::clone(&state))
            .oneshot(
                Request::builder()
                    .uri("/v1/status")
                    .body(Body::empty())
                    .expect("build unauthenticated request"),
            )
            .await
            .expect("send unauthenticated request");
        assert_eq!(unauthorized.status(), StatusCode::UNAUTHORIZED);

        let authorized = build_router(state)
            .oneshot(
                Request::builder()
                    .uri("/v1/status")
                    .header(header::AUTHORIZATION, "Bearer test-secret-token")
                    .body(Body::empty())
                    .expect("build authenticated request"),
            )
            .await
            .expect("send authenticated request");
        assert_eq!(authorized.status(), StatusCode::OK);

        let body = to_bytes(authorized.into_body(), usize::MAX)
            .await
            .expect("read status body");
        let json: serde_json::Value = serde_json::from_slice(&body).expect("parse status json");
        let adapters = json["adapters"].as_array().expect("adapters array");
        assert_eq!(adapters.len(), 2);
        assert_eq!(adapters[0]["id"], "codex-app-server");
        assert_eq!(adapters[1]["id"], "acp");
    }

    #[tokio::test]
    async fn private_routes_check_origin_even_with_valid_credentials() {
        for uri in ["/v1/status", "/v1/events"] {
            for origins in [
                vec!["https://foreign.invalid"],
                vec!["null"],
                vec!["http://tauri.localhost", "http://tauri.localhost"],
            ] {
                let mut request = Request::builder()
                    .uri(uri)
                    .header(header::AUTHORIZATION, "Bearer test-secret-token");
                for origin in origins {
                    request = request.header(header::ORIGIN, origin);
                }
                let response = build_router(test_state())
                    .oneshot(request.body(Body::empty()).expect("build request"))
                    .await
                    .expect("send request");
                assert_eq!(response.status(), StatusCode::FORBIDDEN, "{uri}");
            }
        }

        let response = build_router(test_state())
            .oneshot(
                Request::builder()
                    .uri("/v1/status")
                    .header(header::AUTHORIZATION, "Bearer test-secret-token")
                    .header(header::ORIGIN, "http://tauri.localhost")
                    .body(Body::empty())
                    .expect("build request"),
            )
            .await
            .expect("send request");
        assert_eq!(response.status(), StatusCode::OK);
    }
}
