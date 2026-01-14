use anyhow::Result;
use metrics_common::{protocol::decode, types::Metric};
use std::io::ErrorKind;
use tokio::io::AsyncReadExt;
use tokio::net::TcpListener;
use tokio::sync::mpsc::Sender;

pub async fn start(tx: Sender<Metric>) -> Result<()> {
    let listener = TcpListener::bind("0.0.0.0:9000").await?;
    loop {
        let (mut socket, addr) = listener.accept().await?;
        let tx_clone = tx.clone();
        tokio::spawn(async move {
            loop {
                let mut len_buf = [0u8; 4];
                let len = match socket.read_exact(&mut len_buf).await {
                    Ok(_) => u32::from_be_bytes(len_buf),
                    Err(e) if e.kind() == ErrorKind::UnexpectedEof => {
                        println!("client disconnected");
                        return;
                    }

                    Err(e) => {
                        eprintln!("error reading from {} : {}", addr, e);
                        return;
                    }
                };
                let mut buf = vec![0u8; len as usize];
                match socket.read_exact(&mut buf).await {
                    Ok(0) => {
                        println!("connection closed: {}", addr);
                    }
                    Ok(_) => match decode(buf) {
                        Ok(metric) => {
                            if let Err(e) = tx_clone.send(metric).await {
                                eprintln!("failed to send metric: {}", e);
                            }
                        }
                        Err(e) => {
                            eprintln!("failed to decode {}", e);
                        }
                    },
                    Err(e) => {
                        eprintln!("error reading from {} : {}", addr, e);
                    }
                }
            }
        });
    }
}
