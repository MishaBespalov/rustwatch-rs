use anyhow::Result;
use axum::extract::ws::Message::Text;
use axum::extract::ws::{WebSocket, WebSocketUpgrade};
use axum::response::IntoResponse;
use metrics_common::protocol::read_frame;
use metrics_common::types::{Alert, Metric};
use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::to_string;
use tokio::net::TcpStream;

pub async fn ws_metric_handler(ws: WebSocketUpgrade) -> impl IntoResponse {
    ws.on_upgrade(|socket| async move {
        if let Err(e) = handle_stream::<Metric>(socket, 9003).await {
            eprintln!("webSocket error {}", e)
        }
    })
}

pub async fn ws_alert_handler(ws: WebSocketUpgrade) -> impl IntoResponse {
    ws.on_upgrade(|socket| async move {
        if let Err(e) = handle_stream::<Alert>(socket, 9001).await {
            eprintln!("webSocket error {}", e)
        }
    })
}

pub async fn handle_stream<T>(mut socket: WebSocket, port: u16) -> Result<()>
where
    T: DeserializeOwned + Serialize,
{
    let mut stream = TcpStream::connect(format!("127.0.0.1:{}", port)).await?;
    loop {
        let item: T = read_frame(&mut stream).await?;
        let text = to_string(&item)?;
        socket.send(Text(text.into())).await?
    }
}
