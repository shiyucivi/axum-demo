use axum::{
  Router, 
  extract::Multipart, 
  response::{Response, IntoResponse}, 
  routing::post,
  http::StatusCode
};
use tokio::{
  fs::{self, File},
  io::AsyncWriteExt
};
use std::path::Path;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

#[tokio::main]
async fn main() {
    tracing_subscriber::registry()
        .with(tracing_subscriber::EnvFilter::from_default_env())
        .with(tracing_subscriber::fmt::layer())
        .init();

    let app = Router::new()
        .route("/", post(|| async move { "Hello from `POST /`" }))
        .route("/upload", post(upload_handler));

    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000")
        .await
        .unwrap();
    tracing::debug!("listening on {}", listener.local_addr().unwrap());
    axum::serve(listener, app).await;
}


async fn upload_handler(mut part: Multipart) -> Result<String, Response> {
    while let Some(field) = part.next_field().await.map_err(IntoResponse::into_response)? {
        let name = field.name().map(|s| s.to_string()).unwrap_or("unkown".to_string());
        let file_name = field.file_name().map(|s| s.to_string());
        if let Some(file_name) = file_name {
            let data = field.bytes().await.map_err(IntoResponse::into_response)?;
            let path = format!("./uploads/{}", file_name);
            let path = Path::new(&path);
            let mut file = File::create(path).await.map_err(|s| StatusCode::INTERNAL_SERVER_ERROR.into_response())?;
            file.write_all(&data).await.map_err(|s| StatusCode::INTERNAL_SERVER_ERROR.into_response())?;
        } else {
            let data = field.text().await.map_err(IntoResponse::into_response)?;
            tracing::debug!("{}: {}", name, data);
        }
    }
    Ok("Upload success".to_string())
}

