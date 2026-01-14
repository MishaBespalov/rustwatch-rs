mod collector;
mod sender;

use crate::collector::build_metric;
use anyhow::Result;

#[tokio::main]
async fn main() -> Result<()> {
    let metric = build_metric().await?;
    println!("{:?}", metric);
    sender::send(metric).await?;
    Ok(())
}
