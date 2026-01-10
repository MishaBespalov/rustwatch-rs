use anyhow::Result;
use metrics_common::types::Metric;
use sysinfo::{Disks, Networks, System};
use tokio::time::Interval;

async fn build_metric() -> Result<()> {
    let mut sys = System::new();
    loop {
        sys.refresh_cpu_all();
    }
}
