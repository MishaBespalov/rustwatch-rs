use anyhow::Result;
use metrics_common::{protocol::read_frame, types::Metric};
use tokio::net::TcpListener;
use tokio::sync::mpsc::Sender;
use tracing::{debug, error, info, warn};

pub async fn start(tx: Sender<Metric>) -> Result<()> {
    let listener = TcpListener::bind("0.0.0.0:9000").await?;
    info!("Metric ingestion server listening on 0.0.0.0:9000");
    loop {
        let (mut socket, addr) = listener.accept().await?;
        debug!(%addr, "New agent connection");
        let tx_clone = tx.clone();
        tokio::spawn(async move {
            loop {
                match read_frame(&mut socket).await {
                    Ok(metric) => {
                        if let Err(e) = tx_clone.send(metric).await {
                            warn!(%addr, error = %e, "Failed to send metric to channel");
                        }
                    }
                    Err(e) => {
                        debug!(%addr, error = %e, "Connection closed");
                        break;
                    }
                }
            }
        });
    }
}
