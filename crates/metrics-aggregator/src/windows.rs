use anyhow::Result;
use chrono::{Duration, Utc};
use metrics_common::storage::MetricsStorage;

#[derive(Debug)]
pub struct WindowStats {
    count: u64,
    sum: f64,
    min: f64,
    max: f64,
}

impl WindowStats {
    pub fn avg(&self) -> f64 {
        if self.count == 0 {
            0.0
        } else {
            self.sum / self.count as f64
        }
    }
}

pub fn get_stats(
    metric_storage: &MetricsStorage,
    name: &str,
    host: &str,
    window: Duration,
) -> WindowStats {
    let now = Utc::now().timestamp_millis();
    let time_start = now - window.num_milliseconds();
    let metric_iter = metric_storage.query_range(name, host, time_start, now);
    let mut count = 0;
    let mut sum = 0.0;
    let mut min = f64::MAX;
    let mut max = f64::MIN;
    for metric in metric_iter {
        count += 1;
        sum += metric.value;
        min = f64::min(min, metric.value);
        max = f64::max(max, metric.value);
    }
    WindowStats {
        count,
        sum,
        min,
        max,
    }
}
