use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::time::Duration;
use uuid::Uuid;

#[derive(Deserialize, Serialize, Debug)]
pub enum QueryRequests {
    GetMetrics {
        name: String,
        host: String,
        start: i64,
        end: i64,
    },
}

#[derive(Deserialize, Serialize, Debug)]
pub enum QueryResponse {
    Metrics(Vec<Metric>),
    Error(String),
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Metric {
    pub name: String,
    pub host: String,
    pub value: f64,
    pub timestamp: i64,
    pub tags: HashMap<String, String>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub enum Severity {
    Info,
    Warning,
    Critical,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Alert {
    pub id: Uuid,
    pub rule_name: String,
    pub metric_name: String,
    pub host: String,
    pub value: f64,
    pub threshold: f64,
    pub triggered_at: i64,
    pub severity: Severity,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub enum Condition {
    GreaterThan,
    LessThan,
    Equals,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct AlertRule {
    pub name: String,
    pub metric_name: String,
    pub condition: Condition,
    pub threshold: f64,
    pub window: Duration,
    pub severity: Severity,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct MetricBatch {
    pub host: String,
    pub metrics: Vec<Metric>,
}
