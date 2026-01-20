use anyhow::Result;
use metrics_common::protocol::{read_frame, write_frame};
use metrics_common::storage::MetricsStorage;
use metrics_common::types::{QueryRequests, QueryResponse};
use std::sync::Arc;
use tokio::net::TcpListener;
use tracing::{debug, info, warn};

pub async fn start(storage: Arc<MetricsStorage>) -> Result<()> {
    let listener = TcpListener::bind("0.0.0.0:9002").await?;
    info!("Query server listening on 0.0.0.0:9002");
    loop {
        let (mut socket, addr) = listener.accept().await?;
        debug!(%addr, "New query connection");
        let storage = Arc::clone(&storage);
        tokio::spawn(async move {
            loop {
                match read_frame(&mut socket).await {
                    Ok(QueryRequests::GetMetrics {
                        name,
                        host,
                        start,
                        end,
                    }) => {
                        let metrics: Vec<_> = storage.query_range(&name, &host, start, end).collect();
                        debug!(%addr, %name, %host, count = metrics.len(), "Query executed");
                        let response = QueryResponse::Metrics(metrics);
                        if let Err(e) = write_frame(&mut socket, &response).await {
                            warn!(%addr, error = %e, "Failed to write query response");
                            break;
                        }
                    }
                    Err(e) => {
                        debug!(%addr, error = %e, "Query connection closed");
                        break;
                    }
                }
            }
        });
    }
}
