use anyhow::Result;
use metrics_common::{protocol::read_frame, types::Metric};

use tokio::net::TcpListener;
use tokio::sync::mpsc::Sender;

pub async fn start(tx: Sender<Metric>) -> Result<()> {
    let listener = TcpListener::bind("0.0.0.0:9000").await?;
    loop {
        let (mut socket, addr) = listener.accept().await?;
        let tx_clone = tx.clone();
        tokio::spawn(async move {
            loop {
                match read_frame(&mut socket).await {
                    Ok(metric) => {
                        if let Err(e) = tx_clone.send(metric).await {
                            eprintln!("failed to send metric: {}", e);
                        }
                    }
                    Err(e) => {
                        eprintln!("error reading frame: {} addr: {}", e, addr);
                        break;
                    }
                }
            }
        });
    }
}
