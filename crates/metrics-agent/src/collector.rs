use anyhow::Result;
use chrono::Utc;
use hostname::get;
use metrics_common::types::Metric;
use std::collections::HashMap;
use sysinfo::System;

pub async fn build_metric() -> Result<Metric> {
    let mut sys = System::new();
    // let mut interval = interval(Duration::from_secs(1));
    // interval.set_missed_tick_behavior(MissedTickBehavior::Skip); // or Delay
    // loop {
    // interval.tick().await;
    sys.refresh_cpu_all();
    sys.refresh_memory();
    let cpu_usage = cpu_usage(&sys);
    let host = get()?.to_string_lossy().into_owned();
    let mut tags = HashMap::new();
    let timestamp = Utc::now().timestamp_millis();
    tags.insert("cpu".to_string(), "all".to_string());
    let cpu_metric = Metric {
        name: "cpu.usage".to_string(),
        host,
        value: cpu_usage.into(),
        timestamp,
        tags,
    };
    Ok(cpu_metric)
}

fn cpu_usage(sys: &System) -> f32 {
    let cpus = sys.cpus();
    cpus.iter().map(|c| c.cpu_usage()).sum::<f32>() / cpus.len() as f32
}
