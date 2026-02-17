use axum::{
    serve::Serve,
    Router,
    routing::{get},
    response::{Html},
    debug_handler
};
use tracing;

#[tokio::main]
async fn main() {
    let app = Router::new()
        .route("/", get(handler));
    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000").await.unwrap();
    
    tracing::info!("listening on {}", listener.local_addr().unwrap());
    axum::serve(listener, app).await.unwrap();
}

#[debug_handler]
async fn handler() -> Html<String> {
    Html("<h1>Hello, World!</h1>".into())
}
