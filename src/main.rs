use axum::{Router, extract::Query, http::StatusCode, routing::get};
use serde::Deserialize;
use std::time::Duration;
use tokio::time::sleep;

#[derive(Debug, Deserialize)]
struct DelayParams {
    ms: Option<u64>,
}

async fn delay_handler(Query(params): Query<DelayParams>) -> String {
    let ms = params.ms.unwrap_or(0);

    sleep(Duration::from_millis(ms)).await;

    format!("Waited {} ms.", ms)
}

#[tokio::main]
async fn main() {
    let app = Router::new()
        .route("/", get("Hello! Use /api/delay?ms=yourtimeInMilliseconds"))
        .route("/api/delay", get(delay_handler))
        .fallback(handler_404);

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();

    println!("Server running on http://localhost:3000");

    axum::serve(listener, app).await.unwrap();
}

async fn handler_404() -> (StatusCode, &'static str) {
    (
        StatusCode::NOT_FOUND,
        "Cannot find the route you're looking for.",
    )
}
