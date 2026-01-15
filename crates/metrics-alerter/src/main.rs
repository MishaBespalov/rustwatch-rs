use anyhow::Result;
use metrics_common::protocol::read_frame;
use metrics_common::types::Alert;
use tokio::net::TcpStream;

#[tokio::main]
async fn main() -> Result<()> {
    let mut stream = TcpStream::connect("127.0.0.1:9001").await?;
    loop {
        match read_frame::<Alert, TcpStream>(&mut stream).await {
            Ok(alert) => println!("{:?}", alert),
            Err(e) => {
                eprintln!("failed to read frame: {}", e);
                break;
            }
        }
    }
    Ok(())
}
