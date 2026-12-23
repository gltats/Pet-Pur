use axum::http::StatusCode;
use axum::{Router, extract::State, routing::get};
use sqlx::PgPool;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use tokio::net::TcpListener;
mod config;
mod db;
mod logging;

async fn health_handler() -> &'static str {
    "Pet&Pur backend is running!"
}

async fn readiness_handler(State(state): State<AppState>) -> (StatusCode, &'static str) {
    match sqlx::query("SELECT 1").execute(&state.db).await {
        Ok(_) => {
            let was_healthy = state.db_healthy.swap(true, Ordering::Relaxed);

            if !was_healthy {
                tracing::warn!("Database connection recovered");
            }

            (StatusCode::OK, "Database connection is healthy.")
        }
        Err(error) => {
            let was_healthy = state.db_healthy.swap(false, Ordering::Relaxed);

            if was_healthy {
                tracing::error!(
                    error = %error,
                    "Database connection became unavailable"
                );
            }

            (
                StatusCode::SERVICE_UNAVAILABLE,
                "Database connection is unhealthy.",
            )
        }
    }
}

#[derive(Clone)]
struct AppState {
    db: PgPool,
    db_healthy: Arc<AtomicBool>,
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    logging::init()?;

    let config = config::DatabaseConfig::from_env()?;
    let pool = db::connect(&config).await?;

    let app = Router::new()
        .route("/api/health", get(health_handler))
        .route("/api/readiness", get(readiness_handler))
        .with_state(AppState {
            db: pool,
            db_healthy: Arc::new(AtomicBool::new(true)),
        });

    let listener = TcpListener::bind("0.0.0.0:3000").await?;

    axum::serve(listener, app).await?;

    Ok(())
}
