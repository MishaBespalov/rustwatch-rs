use anyhow::{Result, anyhow};
use metrics_common::{
    protocol::read_frame,
    protocol::write_frame,
    types::{Metric, QueryRequests, QueryResponse},
};
use tokio::net::TcpStream;

pub async fn query_metrics(name: &str, host: &str, start: i64, end: i64) -> Result<Vec<Metric>> {
    let mut stream = TcpStream::connect("127.0.0.1:9002").await?;
    let query_request = QueryRequests::GetMetrics {
        name: name.to_string(),
        host: host.to_string(),
        start,
        end,
    };
    write_frame(&mut stream, &query_request).await?;
    let query_response: QueryResponse = read_frame(&mut stream).await?;
    match query_response {
        QueryResponse::Metrics(metrics) => Ok(metrics),
        QueryResponse::Error(e) => Err(anyhow!(e)),
    }
}
