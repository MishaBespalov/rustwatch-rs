use anyhow::Result;
use metrics_common::types::{AlertRule, Condition, Severity};
use serde::{Deserialize, Serialize};
use std::fs::read_to_string;
use std::path::Path;
use std::time::Duration;
use toml::from_str;

#[derive(Deserialize, Serialize)]
pub struct Config {
    rules: Vec<AlertRuleConfig>,
}

impl Config {
    pub fn from_file(path: impl AsRef<Path>) -> Result<Self> {
        let content = read_to_string(path)?;
        let config: Config = from_str(&content)?;
        Ok(config)
    }
    pub fn into_alert_rules(self) -> Vec<AlertRule> {
        self.rules
            .into_iter()
            .map(|r| r.into_alert_rule())
            .collect()
    }
    pub fn load_rules(path: impl AsRef<Path>) -> Result<Vec<AlertRule>> {
        Ok(Self::from_file(path)?.into_alert_rules())
    }
}

#[derive(Debug, Deserialize, Serialize)]
pub struct AlertRuleConfig {
    pub name: String,
    pub metric_name: String,
    pub condition: Condition,
    pub threshold: f64,
    pub window_secs: u64, // TOML-friendly
    pub severity: Severity,
}

impl AlertRuleConfig {
    pub fn into_alert_rule(self) -> AlertRule {
        AlertRule {
            name: self.name,
            metric_name: self.metric_name,
            condition: self.condition,
            threshold: self.threshold,
            window: Duration::from_secs(self.window_secs),
            severity: self.severity,
        }
    }
}
