use anyhow::Result;
use futures::StreamExt;
use metrics_common::types::{Alert, Metric};
use reqwest::Client;
use tokio_tungstenite::{connect_async, tungstenite::Message};

pub async fn query_metrics(name: &str, host: &str, start: i64, end: i64) -> Result<Vec<Metric>> {
    let client = Client::new();
    let url = format!(
        "http://127.0.0.1:42069/metrics/{}/{}?start={}&end={}",
        name, host, start, end
    );
    let metrics: Vec<Metric> = client.get(&url).send().await?.json().await?;
    Ok(metrics)
}

pub async fn stream_metrics<F>(mut on_metric: F) -> Result<()>
where
    F: FnMut(Metric),
{
    let (mut socket, _) = connect_async("ws://127.0.0.1:42069/ws/metrics").await?;
    while let Some(msg) = socket.next().await {
        match msg? {
            Message::Text(text) => {
                let metric: Metric = serde_json::from_str(&text)?;
                on_metric(metric);
            }
            Message::Close(_) => break,
            _ => {}
        }
    }
    Ok(())
}

pub async fn stream_alerts<F>(mut on_alert: F) -> Result<()>
where
    F: FnMut(Alert),
{
    let (mut socket, _) = connect_async("ws://127.0.0.1:42069/ws/alerts").await?;
    while let Some(msg) = socket.next().await {
        match msg? {
            Message::Text(text) => {
                let alert: Alert = serde_json::from_str(&text)?;
                on_alert(alert);
            }
            Message::Close(_) => break,
            _ => {}
        }
    }
    Ok(())
}

