use axum::{
    Router,
    body::{Body, Bytes},
    extract::{FromRequest, FromRequestParts, Request},
    http::{StatusCode, request, header},
    middleware::{self, Next, from_extractor},
    response::{IntoResponse, Response},
    routing::post,
};
use http_body_util::BodyExt;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

#[tokio::main]
async fn main() {
    tracing_subscriber::registry()
        .with(tracing_subscriber::EnvFilter::from_default_env())
        .with(tracing_subscriber::fmt::layer())
        .init();

    let app = Router::new()
        .route("/", post(handler))
        .layer(from_extractor::<UserAuth>());
    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000")
        .await
        .unwrap();
    tracing::debug!("listening on {}", listener.local_addr().unwrap());
    axum::serve(listener, app).await;
}

async fn handler(request: Request) -> impl IntoResponse {
    "Hello, World!"
}
impl <S> FromRequestParts<S> for UserAuth 
    where S: Send + Sync
{ 
    type Rejection = (StatusCode, String);
    async fn from_request_parts(
            parts: &mut request::Parts,
            state: &S,
        ) -> Result<Self, Self::Rejection> {
        let auth_header = parts.headers.get(header::AUTHORIZATION).and_then(|value| {
            value.to_str().ok()
        });
        match auth_header {
            Some(auth_header) => {
                if auth_header.starts_with("Bearer ") {
                    Ok(UserAuth())
                } else {
                    Err((StatusCode::UNAUTHORIZED, "Invalid authorization header".to_string()))
                }
            },
            None => {
                Err((StatusCode::UNAUTHORIZED, "Authorization header missing".to_string()))
            }
        }
    }
}

struct UserAuth();
