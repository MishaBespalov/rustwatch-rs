use crate::windows::WindowStats;
use chrono::Utc;
use metrics_common::types::{Alert, AlertRule, Condition, Severity};
use uuid::Uuid;

pub fn evaluate_rule(rule: &AlertRule, host: &str, stats: WindowStats) -> Option<Alert> {
    let trigger = match rule.condition {
        Condition::GreaterThan => stats.avg() > rule.threshold,
        Condition::LessThan => stats.avg() < rule.threshold,
        Condition::Equals => stats.avg() == rule.threshold,
    };
    if trigger {
        let alert = Alert {
            id: Uuid::new_v4(),
            rule_name: rule.name.clone(),
            metric_name: rule.metric_name.clone(),
            host: host.to_string(),
            value: stats.avg(),
            threshold: rule.threshold,
            triggered_at: Utc::now().timestamp_millis(),
            severity: rule.severity.clone(),
        };
        Some(alert)
    } else {
        None
    }
}
