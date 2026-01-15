use chrono::Duration;
use std::sync::Arc;

use anyhow::Result;
use tokio::join;
use tokio::sync::{broadcast, mpsc};

use crate::alerts::evaluate_rule;
use crate::config::Config;
use crate::storage::MetricsStorage;
use crate::windows::get_stats;
use metrics_common::types::Alert;
mod alert_server;
mod alerts;
mod config;
mod ingestion;
mod server;
mod storage;
mod windows;

#[tokio::main]
async fn main() -> Result<()> {
    let storage = Arc::new(MetricsStorage::open("./metric-storage")?);
    let (tx, mut rx) = mpsc::channel(32);
    let (alert_tx, alert_rx) = broadcast::channel::<Alert>(32);
    let alert_tx_clone = alert_tx.clone();
    let host = "nixos-btw";
    let storage_ingestion = Arc::clone(&storage);
    let storage_evaluation = Arc::clone(&storage);
    let alert_rules =
        Config::from_file("../../../config/aggregator.example.toml")?.into_alert_rules();
    tokio::spawn(async move {
        loop {
            tokio::time::sleep(tokio::time::Duration::from_secs(10)).await;
            for rule in &alert_rules {
                if let Some(alert) = evaluate_rule(
                    rule,
                    host,
                    get_stats(
                        &storage_evaluation,
                        &rule.name.clone(),
                        host,
                        Duration::seconds(rule.window.as_secs() as i64),
                    ),
                ) {
                    if let Err(e) = alert_tx_clone.send(alert) {
                        eprintln!("failed to send alert: {}", e);
                    }
                }
            }
        }
    });
    tokio::spawn(async move {
        while let Some(metric) = rx.recv().await {
            match storage_ingestion.insert(&metric) {
                Ok(_) => println!("saved metric to the storage: {}", metric.name),

                Err(e) => eprintln!("error while trying to save the metric: {}", e),
            };
        }
    });
    let (server_result, alert_server_result) =
        join!(server::start(tx), alert_server::start(alert_tx));
    server_result?;
    alert_server_result?;
    Ok(())
}
