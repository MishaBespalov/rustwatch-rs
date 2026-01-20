use anyhow::Result;
use chrono::{DateTime, Local, TimeZone};
use metrics_common::types::{Alert, Metric, Severity};

use crate::client::{stream_alerts, stream_metrics};

pub async fn tail_metrics(filter: Option<&str>) -> Result<()> {
    println!("Streaming metrics (Ctrl+C to stop)...\n");
    stream_metrics(|metric| {
        if let Some(f) = filter {
            if !metric.name.contains(f) && !metric.host.contains(f) {
                return;
            }
        }
        print_metric(&metric);
    })
    .await
}

pub async fn tail_alerts(filter: Option<&str>) -> Result<()> {
    println!("Streaming alerts (Ctrl+C to stop)...\n");
    stream_alerts(|alert| {
        if let Some(f) = filter {
            if !alert.metric_name.contains(f) && !alert.host.contains(f) {
                return;
            }
        }
        print_alert(&alert);
    })
    .await
}

fn print_metric(m: &Metric) {
    let ts = format_timestamp(m.timestamp);
    let tags = if m.tags.is_empty() {
        String::new()
    } else {
        let pairs: Vec<String> = m.tags.iter().map(|(k, v)| format!("{}={}", k, v)).collect();
        format!(" {{{}}}", pairs.join(", "))
    };
    println!("[{}] {}@{}: {:.2}{}", ts, m.name, m.host, m.value, tags);
}

fn print_alert(a: &Alert) {
    let ts = format_timestamp(a.triggered_at);
    let severity = match a.severity {
        Severity::Info => "INFO",
        Severity::Warning => "WARN",
        Severity::Critical => "CRIT",
    };
    println!(
        "[{}] [{}] {} - {}@{}: {:.2} (threshold: {:.2})",
        ts, severity, a.rule_name, a.metric_name, a.host, a.value, a.threshold
    );
}

fn format_timestamp(ts: i64) -> String {
    Local
        .timestamp_millis_opt(ts)
        .single()
        .map(|dt: DateTime<Local>| dt.format("%H:%M:%S").to_string())
        .unwrap_or_else(|| ts.to_string())
}
