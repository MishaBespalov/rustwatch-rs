mod query_client;
mod routes;

use anyhow::Result;
use axum::{routing::get, Router};
use routes::metrics::{get_metrics_handler, health_handler};
use routes::ws::{ws_alert_handler, ws_metric_handler};
use tokio::net::TcpListener;
use tower_http::trace::TraceLayer;
use tracing::info;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

#[tokio::main]
async fn main() -> Result<()> {
    tracing_subscriber::registry()
        .with(tracing_subscriber::fmt::layer())
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "metrics_api=info,tower_http=debug".into()),
        )
        .init();

    info!("Starting metrics API server");

    let app = Router::new()
        .route("/health", get(health_handler))
        .route("/metrics/{name}/{host}", get(get_metrics_handler))
        .route("/ws/alerts", get(ws_alert_handler))
        .route("/ws/metrics", get(ws_metric_handler))
        .layer(TraceLayer::new_for_http());

    let listener = TcpListener::bind("0.0.0.0:42069").await?;
    info!("API server listening on http://0.0.0.0:42069");
    info!("Endpoints:");
    info!("  GET /health - Health check");
    info!("  GET /metrics/{{name}}/{{host}}?start=X&end=Y - Query metrics");
    info!("  GET /ws/metrics - WebSocket metrics stream");
    info!("  GET /ws/alerts - WebSocket alerts stream");

    axum::serve(listener, app)
        .with_graceful_shutdown(shutdown_signal())
        .await?;

    info!("API server shutdown complete");
    Ok(())
}

async fn shutdown_signal() {
    tokio::signal::ctrl_c()
        .await
        .expect("Failed to install Ctrl+C handler");
    info!("Received Ctrl+C, initiating graceful shutdown...");
}
