use std::sync::Arc;

use anyhow::Result;
use chrono::Duration;
use tokio::sync::{broadcast, mpsc, watch};
use tokio_util::sync::CancellationToken;
use tracing::{error, info, warn};
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

use crate::alerts::evaluate_rule;
use crate::config::Config;
use crate::windows::get_stats;
use metrics_common::storage::MetricsStorage;
use metrics_common::types::{Alert, AlertRule, Metric};

mod alert_server;
mod alerts;
mod config;
mod ingestion;
mod metrics_stream_server;
mod query_server;
mod server;
mod windows;

const CONFIG_PATH: &str = "./config/aggregator.example.toml";

#[tokio::main]
async fn main() -> Result<()> {
    tracing_subscriber::registry()
        .with(tracing_subscriber::fmt::layer())
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "metrics_aggregator=info".into()),
        )
        .init();

    info!("Starting metrics aggregator");

    let storage = Arc::new(MetricsStorage::open("/tmp/metric-storage")?);
    let (tx, mut rx) = mpsc::channel::<Metric>(32);
    let (alert_tx, _alert_rx) = broadcast::channel::<Alert>(32);
    let (metrics_tx, _metrics_rx) = broadcast::channel::<Metric>(32);
    let metrics_tx_clone = metrics_tx.clone();
    let alert_tx_clone = alert_tx.clone();

    let cancel_token = CancellationToken::new();

    let initial_rules = Config::from_file(CONFIG_PATH)
        .map(|c| c.into_alert_rules())
        .unwrap_or_default();
    let (config_tx, config_rx) = watch::channel(initial_rules);

    let host = "nixos-btw";
    let storage_ingestion = Arc::clone(&storage);
    let storage_evaluation = Arc::clone(&storage);
    let storage_query = Arc::clone(&storage);

    let cancel_reload = cancel_token.clone();
    tokio::spawn(async move {
        let mut interval = tokio::time::interval(tokio::time::Duration::from_secs(30));
        loop {
            tokio::select! {
                _ = cancel_reload.cancelled() => {
                    info!("Config reload task shutting down");
                    break;
                }
                _ = interval.tick() => {
                    match Config::from_file(CONFIG_PATH) {
                        Ok(config) => {
                            let rules = config.into_alert_rules();
                            if config_tx.send(rules).is_err() {
                                warn!("No receivers for config updates");
                            } else {
                                info!("Config reloaded successfully");
                            }
                        }
                        Err(e) => {
                            warn!("Failed to reload config: {}", e);
                        }
                    }
                }
            }
        }
    });

    let cancel_eval = cancel_token.clone();
    let mut config_rx_eval = config_rx.clone();
    tokio::spawn(async move {
        let mut current_rules: Vec<AlertRule> = config_rx_eval.borrow_and_update().clone();
        let mut interval = tokio::time::interval(tokio::time::Duration::from_secs(10));
        loop {
            tokio::select! {
                _ = cancel_eval.cancelled() => {
                    info!("Alert evaluation task shutting down");
                    break;
                }
                _ = config_rx_eval.changed() => {
                    current_rules = config_rx_eval.borrow_and_update().clone();
                    info!("Alert rules updated: {} rules", current_rules.len());
                }
                _ = interval.tick() => {
                    for rule in &current_rules {
                        if let Some(alert) = evaluate_rule(
                            rule,
                            host,
                            get_stats(
                                &storage_evaluation,
                                &rule.metric_name,
                                host,
                                Duration::seconds(rule.window.as_secs() as i64),
                            ),
                        ) {
                            info!(
                                rule = %rule.name,
                                metric = %alert.metric_name,
                                value = %alert.value,
                                threshold = %alert.threshold,
                                "Alert triggered"
                            );
                            if let Err(e) = alert_tx_clone.send(alert) {
                                warn!("Failed to send alert (no receivers): {}", e);
                            }
                        }
                    }
                }
            }
        }
    });

    let cancel_ingestion = cancel_token.clone();
    tokio::spawn(async move {
        loop {
            tokio::select! {
                _ = cancel_ingestion.cancelled() => {
                    info!("Ingestion task shutting down, draining channel...");
                    while let Ok(metric) = rx.try_recv() {
                        let _ = metrics_tx.send(metric.clone());
                        if let Err(e) = storage_ingestion.insert(&metric) {
                            error!("Error saving metric during drain: {}", e);
                        }
                    }
                    info!("Ingestion task shutdown complete");
                    break;
                }
                metric = rx.recv() => {
                    match metric {
                        Some(metric) => {
                            let _ = metrics_tx.send(metric.clone());
                            match storage_ingestion.insert(&metric) {
                                Ok(_) => info!(name = %metric.name, host = %metric.host, "Metric saved"),
                                Err(e) => error!(name = %metric.name, error = %e, "Failed to save metric"),
                            }
                        }
                        None => {
                            info!("Metric channel closed");
                            break;
                        }
                    }
                }
            }
        }
    });

    let cancel_servers = cancel_token.clone();
    tokio::spawn(async move {
        tokio::select! {
            _ = tokio::signal::ctrl_c() => {
                info!("Received Ctrl+C, initiating graceful shutdown...");
                cancel_servers.cancel();
            }
        }
    });

    info!("Starting servers...");
    info!("  Metric ingestion: 0.0.0.0:9000");
    info!("  Alert stream: 0.0.0.0:9001");
    info!("  Query server: 0.0.0.0:9002");
    info!("  Metrics stream: 0.0.0.0:9003");

    let server_cancel = cancel_token.clone();
    let alert_cancel = cancel_token.clone();
    let query_cancel = cancel_token.clone();
    let metrics_cancel = cancel_token.clone();

    let server_handle = tokio::spawn(async move {
        tokio::select! {
            result = server::start(tx) => result,
            _ = server_cancel.cancelled() => {
                info!("Metric server shutting down");
                Ok(())
            }
        }
    });

    let alert_handle = tokio::spawn(async move {
        tokio::select! {
            result = alert_server::start(alert_tx) => result,
            _ = alert_cancel.cancelled() => {
                info!("Alert server shutting down");
                Ok(())
            }
        }
    });

    let query_handle = tokio::spawn(async move {
        tokio::select! {
            result = query_server::start(storage_query) => result,
            _ = query_cancel.cancelled() => {
                info!("Query server shutting down");
                Ok(())
            }
        }
    });

    let metrics_handle = tokio::spawn(async move {
        tokio::select! {
            result = metrics_stream_server::start(metrics_tx_clone) => result,
            _ = metrics_cancel.cancelled() => {
                info!("Metrics stream server shutting down");
                Ok(())
            }
        }
    });

    let _ = tokio::join!(server_handle, alert_handle, query_handle, metrics_handle);

    info!("Aggregator shutdown complete");
    Ok(())
}
