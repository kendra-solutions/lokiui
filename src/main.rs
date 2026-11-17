use axum::{
    Json, Router,
    extract::{Query, State},
    http::{HeaderMap, HeaderValue, StatusCode, header},
    response::{Html, IntoResponse, Response},
    routing::get,
};
use base64::{Engine, engine::general_purpose::STANDARD as BASE64};
use reqwest::Client;
use serde::Deserialize;
use std::{collections::HashMap, env, net::SocketAddr, sync::Arc};
use tower_http::{cors::CorsLayer, trace::TraceLayer};

#[derive(Clone)]
struct AppState {
    client: Client,
    config: Arc<Config>,
}
struct Config {
    loki_url: String,
    tenant_id: Option<String>,
    auth: Auth,
}
enum Auth {
    None,
    Bearer(String),
    Basic(String),
}
#[derive(Deserialize)]
struct LokiQuery {
    query: String,
    start: Option<String>,
    end: Option<String>,
    limit: Option<u32>,
    direction: Option<String>,
}

#[tokio::main]
async fn main() {
    let config = Config::from_env().unwrap_or_else(|message| {
        eprintln!("Configuration error: {message}");
        std::process::exit(1);
    });
    let addr: SocketAddr = env::var("LISTEN_ADDR")
        .unwrap_or_else(|_| "0.0.0.0:3000".into())
        .parse()
        .unwrap_or_else(|_| {
            eprintln!("LISTEN_ADDR must be host:port");
            std::process::exit(1);
        });
    let state = AppState {
        client: Client::new(),
        config: Arc::new(config),
    };
    let app = Router::new()
        .route("/", get(index))
        .route("/api/query_range", get(query_range))
        .route("/health", get(|| async { "ok" }))
        .layer(TraceLayer::new_for_http())
        .layer(CorsLayer::permissive())
        .with_state(state);
    println!("Loki UI listening on http://{addr}");
    let listener = tokio::net::TcpListener::bind(addr)
        .await
        .expect("failed to bind LISTEN_ADDR");
    axum::serve(listener, app).await.expect("server failed");
}
impl Config {
    fn from_env() -> Result<Self, String> {
        let loki_url = env::var("LOKI_URL")
            .map_err(|_| "LOKI_URL is required (for example https://loki.example.com)".to_string())?
            .trim_end_matches('/')
            .to_string();
        let bearer = env::var("LOKI_BEARER_TOKEN").ok().filter(|v| !v.is_empty());
        let username = env::var("LOKI_USERNAME").ok().filter(|v| !v.is_empty());
        let password = env::var("LOKI_PASSWORD").unwrap_or_default();
        if bearer.is_some() && username.is_some() {
            return Err(
                "use either LOKI_BEARER_TOKEN or LOKI_USERNAME/LOKI_PASSWORD, not both".into(),
            );
        }
        let auth = if let Some(token) = bearer {
            Auth::Bearer(token)
        } else if let Some(user) = username {
            Auth::Basic(BASE64.encode(format!("{user}:{password}")))
        } else {
            Auth::None
        };
        Ok(Self {
            loki_url,
            tenant_id: env::var("LOKI_TENANT_ID").ok().filter(|v| !v.is_empty()),
            auth,
        })
    }
}
async fn index() -> Html<&'static str> {
    Html(include_str!("../web/index.html"))
}
async fn query_range(State(state): State<AppState>, Query(params): Query<LokiQuery>) -> Response {
    if params.query.trim().is_empty() {
        return error(StatusCode::BAD_REQUEST, "A LogQL query is required");
    }
    let mut request = state
        .client
        .get(format!("{}/loki/api/v1/query_range", state.config.loki_url))
        .query(&params_to_map(&params));
    if let Some(tenant) = &state.config.tenant_id {
        request = request.header("X-Scope-OrgID", tenant);
    }
    request = match &state.config.auth {
        Auth::None => request,
        Auth::Bearer(token) => request.bearer_auth(token),
        Auth::Basic(token) => request.header(header::AUTHORIZATION, format!("Basic {token}")),
    };
    match request.send().await {
        Ok(response) => {
            let status = response.status();
            let body = response.bytes().await.unwrap_or_default();
            let mut headers = HeaderMap::new();
            headers.insert(
                header::CONTENT_TYPE,
                HeaderValue::from_static("application/json"),
            );
            (
                StatusCode::from_u16(status.as_u16()).unwrap_or(StatusCode::BAD_GATEWAY),
                headers,
                body,
            )
                .into_response()
        }
        Err(e) => error(
            StatusCode::BAD_GATEWAY,
            &format!("Unable to reach Loki: {e}"),
        ),
    }
}
fn params_to_map(params: &LokiQuery) -> HashMap<&str, String> {
    let mut result = HashMap::from([
        ("query", params.query.clone()),
        ("limit", params.limit.unwrap_or(500).min(5000).to_string()),
        (
            "direction",
            params
                .direction
                .clone()
                .unwrap_or_else(|| "BACKWARD".into()),
        ),
    ]);
    if let Some(v) = &params.start {
        result.insert("start", v.clone());
    }
    if let Some(v) = &params.end {
        result.insert("end", v.clone());
    }
    result
}
fn error(status: StatusCode, message: &str) -> Response {
    (
        status,
        Json(serde_json::json!({"status":"error", "error":message})),
    )
        .into_response()
}
