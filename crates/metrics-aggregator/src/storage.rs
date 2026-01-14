use anyhow::Result;
use metrics_common::types::Metric;
use rmp_serde::to_vec;
use sled::{Db, open};

fn make_key<'a>(metric: &'a str, host: &'a str, timestamp: i64) -> Vec<u8> {
    format!("{}:{}:{:016}", metric, host, timestamp).into_bytes()
}

pub struct MetricsStorage {
    db: Db,
}

impl MetricsStorage {
    pub fn open(path: &str) -> Result<Self> {
        let db = open(path)?;

        Ok(Self { db })
    }
    pub fn insert(&self, metric: &Metric) -> Result<()> {
        let key = make_key(&metric.name, &metric.host, metric.timestamp);
        let bytes = to_vec(metric)?;
        self.db.insert(key, bytes)?;
        Ok(())
    }
    pub fn query_range<'a>(
        &'a self,
        name: &str,
        host: &str,
        time_start: i64,
        time_end: i64,
    ) -> impl Iterator<Item = Metric> + 'a {
        let start_key = make_key(name, host, time_start);
        let end_key = make_key(name, host, time_end);
        self.db.range(start_key..=end_key).filter_map(|res| {
            let (_k, v) = res.ok()?;
            rmp_serde::from_slice(&v).ok()
        })
    }
}
