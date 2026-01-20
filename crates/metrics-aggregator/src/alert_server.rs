use anyhow::Result;
use metrics_common::protocol::write_frame;
use metrics_common::types::Alert;
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::broadcast::{Receiver, Sender};
use tracing::{debug, info};

pub async fn start(alert_tx: Sender<Alert>) -> Result<()> {
    let listener = TcpListener::bind("0.0.0.0:9001").await?;
    info!("Alert stream server listening on 0.0.0.0:9001");
    loop {
        let alert_rx = alert_tx.subscribe();
        let (socket, addr) = listener.accept().await?;
        debug!(%addr, "New alert subscriber");
        tokio::spawn(async move {
            match handle_alert_connection(socket, alert_rx).await {
                Ok(_) => {}
                Err(e) => {
                    debug!(%addr, error = %e, "Alert subscriber disconnected");
                }
            }
        });
    }
}
pub async fn handle_alert_connection(
    mut socket: TcpStream,
    mut alert_rx: Receiver<Alert>,
) -> Result<()> {
    loop {
        let alert = alert_rx.recv().await?;
        write_frame(&mut socket, &alert).await?;
    }
}
