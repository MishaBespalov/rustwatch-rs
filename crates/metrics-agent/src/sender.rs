use anyhow::Result;
use metrics_common::protocol;
use metrics_common::types::Metric;
use tokio::io::AsyncWriteExt;
use tokio::net::TcpStream;

pub async fn send(metric: Metric) -> Result<()> {
    let mut stream = TcpStream::connect("127.0.0.1:9000").await?;
    let bytes = protocol::encode(&metric)?;

    stream.write_all(&bytes).await?;
    Ok(())
}
