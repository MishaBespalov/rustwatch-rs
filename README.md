# rustwatch-rs

A lightweight metrics monitoring system written in Rust, demonstrating async patterns with Tokio, channel-based communication, and multi-binary architecture.

## Overview

metrics-rs is a complete metrics collection, aggregation, alerting, and querying system consisting of multiple components:

- **metrics-agent**: Lightweight daemon collecting system metrics from machines
- **metrics-aggregator**: Central processing hub for ingestion, windowing, and alerting
- **metrics-api**: HTTP/WebSocket API for queries and streaming
- **metrics-cli**: Command-line interface for interacting with the system
- **metrics-alerter**: Alert notification service

## Architecture

```
                    Your Machines
  +---------+  +---------+  +---------+
  | Agent 1 |  | Agent 2 |  | Agent 3 |  ...
  +----+----+  +----+----+  +----+----+
       |            |            |
       +------------+------------+
                    | TCP (port 9000)
                    v
  +-------------------------------------+
  |           Aggregator                |
  |  +----------+  +----------------+   |
  |  | Ingestion|--| Window Manager |   |
  |  |  (mpsc)  |  |  (time buckets)|   |
  |  +----------+  +-------+--------+   |
  |                        |            |
  |        +---------------+----------+ |
  |        |               |          | |
  |        v               v          v |
  |  +----------+    +----------+   +---+---+
  |  | Storage  |    |broadcast |   | watch |
  |  | (sled)   |    | (alerts) |   |(config)|
  |  +-----+----+    +----+-----+   +-------+
  +--------+--------------|-------------------+
           |              |
           v              v
  +---------------+  +---------------+
  | API Server    |  | Alert Service |
  | (Axum)        |  | (webhook)     |
  +-------+-------+  +---------------+
          |
          v
  +---------------+
  |   CLI Client  |
  +---------------+
```

## Quick Start

### Prerequisites

- Rust 1.75+ (2024 edition)
- Linux (for system metrics collection)

### Building

```bash
cargo build --release
```

### Running

1. **Start the Aggregator** (central hub):
```bash
./target/release/metrics-aggregator
```

2. **Start the API Server**:
```bash
./target/release/metrics-api
```

3. **Start the Agent** (on each machine to monitor):
```bash
./target/release/metrics-agent
```

4. **Use the CLI**:
```bash
# Query historical metrics
./target/release/metrics-cli query cpu.usage --host myserver --last 5m

# Stream live metrics
./target/release/metrics-cli tail metrics

# Stream live alerts
./target/release/metrics-cli tail alerts --filter cpu
```

## Components

### metrics-agent

Collects system metrics and streams them to the aggregator.

**Collected Metrics:**
- `cpu.usage` - CPU utilization percentage
- `memory.used` - Memory usage in bytes
- `memory.total` - Total memory
- `disk.used` - Disk usage
- `disk.total` - Total disk space

**Configuration:** `config/agent.example.toml`

### metrics-aggregator

Central processing hub handling:
- Metric ingestion via TCP (port 9000)
- Time window aggregation (1m, 5m, 15m, 1h)
- Alert rule evaluation
- Persistent storage (sled embedded database)
- Alert broadcasting (port 9001)
- Query serving (port 9002)
- Metrics streaming (port 9003)

**Features:**
- Graceful shutdown with in-flight data draining
- Hot config reload (every 30 seconds)
- Structured logging with tracing

**Configuration:** `config/aggregator.example.toml`

### metrics-api

HTTP/WebSocket API server (port 42069):

**Endpoints:**
- `GET /health` - Health check
- `GET /metrics/{name}/{host}?start=X&end=Y` - Query historical metrics
- `GET /ws/metrics` - WebSocket stream of all metrics
- `GET /ws/alerts` - WebSocket stream of alerts

### metrics-cli

Command-line interface:

```bash
# Query metrics
metrics-cli query <metric> --host <host> --last <duration>

# Stream live data
metrics-cli tail metrics [--filter <expr>]
metrics-cli tail alerts [--filter <expr>]

# Manage alerts (coming soon)
metrics-cli alerts list|create|delete
```

## Configuration

### Alert Rules

Alert rules are defined in `config/aggregator.example.toml`:

```toml
[[alert_rules]]
name = "high_cpu"
metric_name = "cpu.usage"
condition = "GreaterThan"
threshold = 80.0
window_secs = 60
severity = "Warning"

[[alert_rules]]
name = "critical_memory"
metric_name = "memory.used"
condition = "GreaterThan"
threshold = 90.0
window_secs = 300
severity = "Critical"
```

**Conditions:** `GreaterThan`, `LessThan`, `Equals`
**Severities:** `Info`, `Warning`, `Critical`

## Wire Protocol

Components communicate using length-prefixed MessagePack frames:

```
[4 bytes: length (u32 big-endian)][payload: MessagePack encoded message]
```

## Ports

| Service | Port | Description |
|---------|------|-------------|
| Aggregator - Metrics | 9000 | Agent metric ingestion |
| Aggregator - Alerts | 9001 | Alert stream subscription |
| Aggregator - Query | 9002 | Metric queries |
| Aggregator - Stream | 9003 | Live metrics stream |
| API Server | 42069 | HTTP/WebSocket API |

## Tech Stack

| Purpose | Crate |
|---------|-------|
| Async runtime | `tokio` |
| HTTP API | `axum` |
| Serialization | `serde` + `rmp-serde` |
| Storage | `sled` |
| CLI | `clap` |
| Tracing | `tracing` + `tracing-subscriber` |
| Time | `chrono` |
| Config | `toml` + `serde` |
| System metrics | `sysinfo` |

## Development

### Running Tests

```bash
cargo test
```

### Logging

Set the `RUST_LOG` environment variable:

```bash
# Debug logs for aggregator
RUST_LOG=metrics_aggregator=debug ./target/release/metrics-aggregator

# Trace everything
RUST_LOG=trace ./target/release/metrics-aggregator
```

## License

MIT
