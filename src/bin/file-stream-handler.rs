use axum::{
    body::Body,
    http::{StatusCode, HeaderMap, header},
    response::IntoResponse,
    routing::post,
    Router,
};
use tokio_stream::{
    StreamExt
};
use tokio_util::{
	io::{ReaderStream},
};
use tokio::{io::AsyncWriteExt, fs::File};
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};
use std::convert::Infallible;


#[tokio::main]
async fn main() {
	tracing_subscriber::registry()
    .with(tracing_subscriber::EnvFilter::from_default_env())
    .with(tracing_subscriber::fmt::layer())
    .init();
	
    let app = Router::new()
      .route("/upload", post(upload_stream_handler))
      .route("/download", post(download_stream_handler));

    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000").await.unwrap();
	tracing::debug!("listening on {}", listener.local_addr().unwrap());
    axum::serve(listener, app).await.unwrap();
}
async fn upload_stream_handler(mut body: Body) -> Result<impl IntoResponse, (StatusCode, String)> {
	tracing::debug!("start upload");
	let mut file = tokio::fs::File::create("upload.bin")
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
	let mut body_stream = body.into_data_stream();
	while let Some(chunk) =  body_stream.next().await {
		let chunk = chunk.map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
		file.write_all(&chunk)
			.await
			.map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
	}
    Ok((StatusCode::OK, "upload success"))
}
async fn download_stream_handler(path: String) -> Result<impl IntoResponse, (StatusCode, String)> {
	tracing::debug!("start download");
	let file = File::open("hello.txt")
        .await
        .map_err(|_| (StatusCode::NOT_FOUND, "File not found".to_string()))?;
	let stream = ReaderStream::new(file);
	let body = Body::from_stream(stream);
	let mut headers = HeaderMap::new();
	headers.insert(header::CONTENT_TYPE, header::HeaderValue::from_static("application/octet-stream"));
	headers.insert(
        header::CONTENT_DISPOSITION,
        header::HeaderValue::from_str(&format!("attachment; filename=\"{}\"", "hello.txt"))
            .map_err(|_| {
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "Invalid filename".to_string(),
                )
            })?,
    );
	Ok((StatusCode::OK, headers, body))
}