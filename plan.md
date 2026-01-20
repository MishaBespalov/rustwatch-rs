# Rustwatch-RS Project Plan

## Overview

A lightweight metrics monitoring system written in Rust, demonstrating advanced async patterns with Tokio, channel-based communication, and multi-binary architecture.

---

## Architecture

```
┌─────────────────────────────────────────────────────────────────────────────┐
│                              Your Machines                                  │
│  ┌─────────┐  ┌─────────┐  ┌─────────┐                                      │
│  │ Agent 1 │  │ Agent 2 │  │ Agent 3 │  ...                                 │
│  └────┬────┘  └────┬────┘  └────┬────┘                                      │
│       │            │            │                                           │
│       └────────────┼────────────┘                                           │
│                    │ TCP streams                                            │
│                    ▼                                                        │
│  ┌─────────────────────────────────────┐                                    │
│  │           Aggregator                │                                    │
│  │  ┌───────────┐  ┌────────────────┐  │                                    │
│  │  │ Ingestion │──│ Window Manager │  │                                    │
│  │  │  (mpsc)   │  │  (time buckets)│  │                                    │
│  │  └───────────┘  └───────┬────────┘  │                                    │
│  │                         │           │                                    │
│  │         ┌───────────────┼───────────┤                                    │
│  │         │               │           │                                    │
│  │         ▼               ▼           │                                    │
│  │  ┌──────────┐    ┌──────────┐       │                                    │
│  │  │ Storage  │    │ Alert TX │       │                                    │
│  │  │ (sqlite/ │    │(broadcast)│      │                                    │
│  │  │  sled)   │    └─────┬────┘       │                                    │
│  │  └────┬─────┘          │            │                                    │
│  └───────┼────────────────┼────────────┘                                    │
│          │                │                                                 │
│          ▼                ▼                                                 │
│  ┌──────────────┐  ┌──────────────┐                                         │
│  │ Dashboard API│  │ Alert Service│                                         │
│  │   (axum)     │  │  (webhook,   │                                         │
│  │              │  │   slack)     │                                         │
│  └──────┬───────┘  └──────────────┘                                         │
│         │                                                                   │
│         ▼                                                                   │
│  ┌──────────────┐                                                           │
│  │   CLI/TUI    │                                                           │
│  └──────────────┘                                                           │
└─────────────────────────────────────────────────────────────────────────────┘
```

---

## Binaries

### 1. metrics-agent
Lightweight daemon that runs on each monitored machine.

**Responsibilities:**
- Collect system metrics (CPU, memory, disk, network)
- Optionally scrape application metrics
- Batch and stream to aggregator
- Handle reconnection with backoff

**Key async patterns:**
- `tokio::time::interval` for collection loops
- `mpsc` channel to batch metrics before sending
- Reconnection logic with exponential backoff

**Config:** `/etc/metrics-agent.toml`

---

### 2. metrics-aggregator
Central processing hub.

**Responsibilities:**
- Accept connections from agents
- Ingest metrics into processing pipeline
- Maintain sliding time windows (1m, 5m, 15m, 1h)
- Evaluate alert rules
- Persist to embedded DB
- Broadcast alerts

**Key async patterns:**
- `mpsc` for ingestion pipeline (with backpressure)
- `broadcast` channel for alert fanout
- `watch` channel for config hot-reload
- `tokio::select!` for multiplexing
- Task per connection + shared state

**Ports:**
- Agent connections: 9000
- Alert subscription: 9001

---

### 3. metrics-alerter
Alert notification service.

**Responsibilities:**
- Subscribe to aggregator alert stream
- Deduplicate alerts
- Send to destinations (webhook, Slack, email)
- Rate limiting / cooldowns

**Key async patterns:**
- `broadcast::Receiver` for subscription
- `mpsc` internal queue with rate limiting
- `tokio::time::sleep` for cooldowns

---

### 4. metrics-api
HTTP API for queries and management.

**Responsibilities:**
- Query historical metrics
- Get current values
- CRUD alert rules
- WebSocket for live streaming

**Key async patterns:**
- Axum with shared state
- WebSocket upgrade
- `watch` channel for live updates

**Port:** 8080

---

### 5. metrics-cli
Command line interface.

**Responsibilities:**
- Query metrics
- Manage alert rules
- Tail live metrics/alerts
- Push test metrics

**Commands:**
```
metrics-cli query <metric> --host <host> --last <duration>
metrics-cli alerts list|create|delete
metrics-cli tail --filter <expr>
metrics-cli push <metric> <value>
```

---

## Data Types

### Metric
```
name: String        # "cpu.usage", "memory.available"
host: String        # "server-1"
value: f64
timestamp: i64      # unix milliseconds
tags: Map<String, String>
```

### Alert
```
id: UUID
rule_name: String
metric_name: String
host: String
value: f64
threshold: f64
triggered_at: i64
severity: Severity (Info | Warning | Critical)
```

### AlertRule
```
name: String
metric_name: String
condition: Condition (GreaterThan | LessThan | Equals)
threshold: f64
window: Duration
severity: Severity
```

### MetricBatch
```
host: String
metrics: Vec<Metric>
```

---

## Channel Architecture

```
Aggregator internal channels:

┌─────────────────┐     mpsc (bounded)      ┌─────────────────┐
│ Connection      │ ───────────────────────▶│ Ingestion       │
│ Handlers        │                         │ Processor       │
└─────────────────┘                         └────────┬────────┘
                                                     │
                                                     ▼
                                            ┌─────────────────┐
                                            │ Window Manager  │
                                            │ + Alert Eval    │
                                            └────────┬────────┘
                                                     │
                              ┌───────────────┬──────┴──────┐
                              ▼               ▼             ▼
                        ┌──────────┐   ┌──────────┐  ┌──────────┐
                        │ Storage  │   │ broadcast│  │  watch   │
                        │ Writer   │   │ (alerts) │  │ (config) │
                        └──────────┘   └──────────┘  └──────────┘
```

**Channel types:**
- `mpsc` — Many producers, single consumer (ingestion pipeline)
- `broadcast` — Single producer, many consumers (alert fanout)
- `watch` — Single value, many watchers (config reload)

---

## Wire Protocol

**Transport:** TCP with length-prefixed frames

**Frame format:**
```
[4 bytes: length (u32 big-endian)][payload: MessagePack encoded message]
```

**Message types:**
- `MetricBatch` — Agent → Aggregator
- `Alert` — Aggregator → Alerter (via separate subscription port)
- `Ack` — Acknowledgment

---

## Project Structure

```
metrics-rs/
├── Cargo.toml                    # workspace
├── README.md
├── CLAUDE.md
├── GEMINI.md
├── plan.md                       # this file
├── docs/
│   ├── architecture.md
│   └── wire-protocol.md
├── config/
│   ├── agent.example.toml
│   ├── aggregator.example.toml
│   └── alerter.example.toml
├── crates/
│   ├── metrics-common/
│   │   ├── Cargo.toml
│   │   └── src/
│   │       ├── lib.rs
│   │       ├── types.rs          # Metric, Alert, AlertRule
│   │       ├── protocol.rs       # wire protocol encode/decode
│   │       └── config.rs         # shared config types
│   ├── metrics-agent/
│   │   ├── Cargo.toml
│   │   └── src/
│   │       ├── main.rs
│   │       ├── collector.rs      # system metrics collection
│   │       ├── sender.rs         # network sending with retry
│   │       └── config.rs
│   ├── metrics-aggregator/
│   │   ├── Cargo.toml
│   │   └── src/
│   │       ├── main.rs
│   │       ├── server.rs         # TCP listener, connection handling
│   │       ├── ingestion.rs      # channel consumer, processing
│   │       ├── windows.rs        # time window aggregation
│   │       ├── alerts.rs         # rule evaluation
│   │       ├── storage.rs        # database operations
│   │       └── config.rs
│   ├── metrics-alerter/
│   │   ├── Cargo.toml
│   │   └── src/
│   │       ├── main.rs
│   │       ├── subscriber.rs     # connect to aggregator
│   │       ├── notifiers/
│   │       │   ├── mod.rs
│   │       │   ├── webhook.rs
│   │       │   └── slack.rs
│   │       └── config.rs
│   ├── metrics-api/
│   │   ├── Cargo.toml
│   │   └── src/
│   │       ├── main.rs
│   │       ├── routes/
│   │       │   ├── mod.rs
│   │       │   ├── metrics.rs
│   │       │   ├── alerts.rs
│   │       │   └── ws.rs         # websocket
│   │       └── config.rs
│   └── metrics-cli/
│       ├── Cargo.toml
│       └── src/
│           ├── main.rs
│           ├── commands/
│           │   ├── mod.rs
│           │   ├── query.rs
│           │   ├── alerts.rs
│           │   └── tail.rs
│           └── client.rs         # API client
├── examples/
│   └── docker-compose.yml
└── benches/
    └── ingestion_throughput.rs
```

---

## Tech Stack

| Purpose          | Crate                          |
|------------------|--------------------------------|
| Async runtime    | `tokio`                        |
| HTTP API         | `axum`                         |
| Serialization    | `serde` + `rmp-serde`          |
| Storage          | `sled` or `rusqlite`           |
| CLI              | `clap`                         |
| Tracing          | `tracing` + `tracing-subscriber` |
| Time             | `chrono`                       |
| Config           | `toml` + `serde`               |
| System metrics   | `sysinfo`                      |

---

## Build Order

### Phase 1: Foundation
**Step 1** — Workspace setup with all crate stubs
**Step 2** — Core data types in metrics-common with serde

### Phase 2: Agent → Aggregator Pipeline  
**Step 3** — Agent: collect one metric, print to stdout
**Step 4** — Wire protocol: encode/decode in metrics-common
**Step 5** — Aggregator: TCP listener, accept and print
**Step 6** — Agent: connect and send to aggregator
**Step 7** — Aggregator: mpsc ingestion channel

### Phase 3: Processing & Storage
**Step 8** — Aggregator: embedded DB storage
**Step 9** — Aggregator: time window aggregation

### Phase 4: Alerting
**Step 10** — Alert rule definition and config loading
**Step 11** — Alert broadcast channel in aggregator
**Step 12** — Alerter service binary

### Phase 5: Query Interface
**Step 13** — API: basic Axum server
**Step 14** — API: query endpoints
**Step 15** — API: WebSocket live streaming

### Phase 6: CLI & Polish
**Step 16** — CLI: basic commands
**Step 17** — CLI: live tail via WebSocket
**Step 18** — Graceful shutdown, hot reload, error handling

### Phase 7: Documentation & Demo
**Step 19** — README, architecture docs
**Step 20** — Docker compose demo environment

---

## Quality Goals

**Must have:**
- Backpressure handling (bounded channels, drop strategies)
- Graceful shutdown (drain in-flight data)
- Structured logging with `tracing`
- Unit tests for core logic
- Integration tests for pipeline

**Nice to have:**
- Benchmarks (ingestion throughput)
- Property-based tests for windowing
- TUI dashboard with `ratatui`
- Prometheus scrape compatibility

---

## Checkpoints

After each checkpoint, the system should be demonstrably working:

1. **After Step 7:** Metrics flow from agent to aggregator (visible in logs)
2. **After Step 9:** Metrics are stored and aggregated (query via debug endpoint or logs)
3. **After Step 12:** Alerts trigger and notify (see webhook/stdout)
4. **After Step 15:** Full system queryable via HTTP
5. **After Step 18:** Production-ready quality (shutdown, errors, observability)

---

## Current Progress

**Current step:** 20

