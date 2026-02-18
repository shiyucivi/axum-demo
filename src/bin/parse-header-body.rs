use axum::{
    http::{HeaderMap},
    extract::{Json},
    Router,
    routing::post,
};
use serde::{Deserialize, Serialize};
use headers::Header;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};


#[tokio::main]
async fn main() {
    let app = Router::new().route("/", post(handler));

    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000")
        .await
        .unwrap();
    tracing::debug!("listening on {}", listener.local_addr().unwrap());
    axum::serve(listener, app).await.unwrap();
}
#[derive(Deserialize, Serialize)]
struct Payload {
    foo: String,
}
async fn handler(headers: HeaderMap, Json(json_body): Json<Payload>) -> String {
    let user_agent = headers
        .get("user-agent")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("Unknown");

    format!("User-Agent: {}", user_agent)
}
