use anyhow::Result;
use metrics_common::protocol::write_frame;
use metrics_common::types::Metric;
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::broadcast::{Receiver, Sender};
use tracing::{debug, info};

pub async fn start(metrics_tx: Sender<Metric>) -> Result<()> {
    let listener = TcpListener::bind("0.0.0.0:9003").await?;
    info!("Metrics stream server listening on 0.0.0.0:9003");
    loop {
        let metrics_rx = metrics_tx.subscribe();
        let (socket, addr) = listener.accept().await?;
        debug!(%addr, "New metrics stream subscriber");
        tokio::spawn(async move {
            match handle_metrics_connection(socket, metrics_rx).await {
                Ok(_) => {}
                Err(e) => {
                    debug!(%addr, error = %e, "Metrics subscriber disconnected");
                }
            }
        });
    }
}
pub async fn handle_metrics_connection(
    mut socket: TcpStream,
    mut metrics_rx: Receiver<Metric>,
) -> Result<()> {
    loop {
        let metrics = metrics_rx.recv().await?;
        write_frame(&mut socket, &metrics).await?;
    }
}
