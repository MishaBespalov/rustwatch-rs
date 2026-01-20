mod client;
mod commands;

use anyhow::{bail, Result};
use chrono::Utc;
use clap::{Parser, Subcommand};
use client::query_metrics;
use commands::tail::{tail_alerts, tail_metrics};

#[derive(Parser, Debug)]
#[command(name = "metrics-cli")]
#[command(about = "CLI for querying and streaming metrics")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand, Debug)]
enum Commands {
    /// Query historical metrics
    Query {
        /// Metric name
        metric: String,
        /// Host name
        #[arg(long)]
        host: String,
        /// Time window (e.g., 5m, 1h, 1d)
        #[arg(long)]
        last: String,
    },
    /// Manage alert rules
    Alerts {
        #[command(subcommand)]
        action: AlertsActions,
    },
    /// Stream live metrics or alerts
    Tail {
        /// What to stream: "metrics" or "alerts"
        #[arg(default_value = "metrics")]
        stream: String,
        /// Optional filter (matches metric name or host)
        #[arg(long)]
        filter: Option<String>,
    },
    /// Push a test metric
    Push {
        /// Metric name
        metric: String,
        /// Metric value
        value: f64,
    },
}

#[derive(Subcommand, Debug)]
enum AlertsActions {
    /// List all alert rules
    List,
    /// Create a new alert rule
    Create,
    /// Delete an alert rule
    Delete,
}

#[tokio::main]
async fn main() -> Result<()> {
    let cli = Cli::parse();

    match cli.command {
        Commands::Query { metric, host, last } => {
            let end = Utc::now().timestamp_millis();
            let start = end - parse_duration(&last)?;
            let metrics = query_metrics(&metric, &host, start, end).await?;
            for m in metrics {
                println!(
                    "[{}] {}@{}: {:.2}",
                    m.timestamp, m.name, m.host, m.value
                );
            }
        }
        Commands::Alerts { action } => match action {
            AlertsActions::List => {
                eprintln!("Alert list not yet implemented");
            }
            AlertsActions::Create => {
                eprintln!("Alert create not yet implemented");
            }
            AlertsActions::Delete => {
                eprintln!("Alert delete not yet implemented");
            }
        },
        Commands::Tail { stream, filter } => match stream.as_str() {
            "metrics" => {
                tail_metrics(filter.as_deref()).await?;
            }
            "alerts" => {
                tail_alerts(filter.as_deref()).await?;
            }
            _ => {
                bail!("Unknown stream type '{}'. Use 'metrics' or 'alerts'.", stream);
            }
        },
        Commands::Push { metric, value } => {
            eprintln!("Push not yet implemented: {} = {}", metric, value);
        }
    }
    Ok(())
}

pub fn parse_duration(s: &str) -> Result<i64> {
    let len = s.len();
    let (num, unit) = s.split_at(len - 1);
    let num: i64 = num.parse()?;
    let mills = match unit {
        "s" => num * 1000,
        "m" => num * 60 * 1000,
        "h" => num * 60 * 60 * 1000,
        "d" => num * 60 * 60 * 24 * 1000,
        _ => bail!("unknown unit {}", unit),
    };
    Ok(mills)
}
