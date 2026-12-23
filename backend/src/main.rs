use axum::{Router, routing::get};
use tokio::net::TcpListener;

async fn health_handler() -> &'static str {
    "Pet&Pur backend is running!"
}

#[tokio::main]
async fn main() {
    let app = Router::new().route("/api/health", get(health_handler));

    let listener = TcpListener::bind("0.0.0.0:3000").await.unwrap();

    axum::serve(listener, app).await.unwrap();
}
