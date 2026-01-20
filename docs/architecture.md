# Architecture

## System Overview

metrics-rs follows a distributed architecture with clear separation of concerns:

```
Agents (N) -> Aggregator (1) -> API (1) -> Clients (N)
                    |
                    v
              Alert Service
```

## Component Details

### 1. metrics-agent

**Purpose:** Lightweight daemon that runs on each monitored machine.

**Responsibilities:**
- Collect system metrics (CPU, memory, disk, network)
- Batch metrics before sending
- Handle reconnection with exponential backoff
- Optionally scrape application metrics

**Async Patterns:**
- `tokio::time::interval` - Collection loops at fixed intervals
- `mpsc` channel - Batching metrics before network send
- Reconnection logic with exponential backoff

**Data Flow:**
```
sysinfo collection -> batch buffer -> TCP stream -> Aggregator
                           |
                     interval tick
```

### 2. metrics-aggregator

**Purpose:** Central processing hub that receives, processes, stores, and broadcasts metrics.

**Internal Architecture:**
```
                    +------------------+
                    |   TCP Listener   |
                    |   (port 9000)    |
                    +--------+---------+
                             |
                             v
+----------------+    +------+------+
| Connection     |--->| mpsc channel|
| Handlers (N)   |    | (bounded)   |
+----------------+    +------+------+
                             |
                             v
                    +--------+---------+
                    | Ingestion Task   |
                    | - Store to sled  |
                    | - Broadcast      |
                    +--------+---------+
                             |
        +--------------------+--------------------+
        |                    |                    |
        v                    v                    v
+-------+-------+   +--------+--------+  +-------+-------+
| Storage (sled)|   | Alert Evaluator |  | Metrics       |
|               |   | - Load rules    |  | Broadcast     |
|               |   | - Check windows |  | Channel       |
+---------------+   | - Send alerts   |  +-------+-------+
                    +--------+--------+          |
                             |                   |
                             v                   v
                    +--------+--------+  +-------+-------+
                    | Alert Broadcast |  | Stream Server |
                    | Channel         |  | (port 9003)   |
                    +--------+--------+  +---------------+
                             |
                             v
                    +--------+--------+
                    | Alert Server    |
                    | (port 9001)     |
                    +-----------------+
```

**Servers:**
| Port | Server | Purpose |
|------|--------|---------|
| 9000 | Ingestion | Accept metrics from agents |
| 9001 | Alerts | Stream alerts to subscribers |
| 9002 | Query | Handle metric queries |
| 9003 | Stream | Live metrics subscription |

**Channel Architecture:**
- `mpsc` (bounded) - Ingestion pipeline with backpressure
- `broadcast` - Alert fanout to multiple subscribers
- `broadcast` - Metrics fanout for streaming
- `watch` - Config hot-reload notifications

**Graceful Shutdown:**
1. Receive SIGINT (Ctrl+C)
2. Cancel all tasks via `CancellationToken`
3. Drain in-flight metrics from channels
4. Close TCP listeners
5. Flush storage

### 3. metrics-api

**Purpose:** HTTP/WebSocket gateway for external clients.

**Architecture:**
```
                    +------------------+
                    |   Axum Router    |
                    +--------+---------+
                             |
        +--------------------+--------------------+
        |                    |                    |
        v                    v                    v
+-------+-------+   +--------+--------+  +-------+-------+
| /health       |   | /metrics/{n}/{h}|  | /ws/metrics   |
| Health check  |   | Query TCP:9002  |  | Proxy TCP:9003|
+---------------+   +-----------------+  +---------------+
                                                  |
                                         +-------+-------+
                                         | /ws/alerts    |
                                         | Proxy TCP:9001|
                                         +---------------+
```

**WebSocket Proxying:**
The API acts as a protocol bridge:
1. Accept WebSocket connection from client
2. Connect to internal TCP server
3. Read MessagePack frames from TCP
4. Convert to JSON
5. Send as WebSocket text messages

### 4. metrics-cli

**Purpose:** User-facing command-line interface.

**Commands:**
```
metrics-cli
├── query      # Historical metrics via HTTP
├── tail       # Live streaming via WebSocket
│   ├── metrics
│   └── alerts
├── alerts     # Alert rule management
│   ├── list
│   ├── create
│   └── delete
└── push       # Send test metrics
```

### 5. metrics-alerter

**Purpose:** Dedicated alert notification service.

**Responsibilities:**
- Subscribe to aggregator alert stream
- Deduplicate alerts
- Apply rate limiting / cooldowns
- Send to destinations (webhook, Slack, email)

## Data Types

### Metric
```rust
struct Metric {
    name: String,        // "cpu.usage", "memory.used"
    host: String,        // "server-1"
    value: f64,
    timestamp: i64,      // Unix milliseconds
    tags: HashMap<String, String>,
}
```

### Alert
```rust
struct Alert {
    id: Uuid,
    rule_name: String,
    metric_name: String,
    host: String,
    value: f64,
    threshold: f64,
    triggered_at: i64,
    severity: Severity,  // Info | Warning | Critical
}
```

### AlertRule
```rust
struct AlertRule {
    name: String,
    metric_name: String,
    condition: Condition,  // GreaterThan | LessThan | Equals
    threshold: f64,
    window: Duration,
    severity: Severity,
}
```

## Storage

Uses sled embedded database with key format:
```
metric_name:host:timestamp
```

Where timestamp is zero-padded to 16 digits for lexicographic ordering.

**Operations:**
- `insert(metric)` - Store single metric
- `query_range(name, host, start, end)` - Range scan by time

## Time Windows

Alert evaluation uses sliding time windows:

```
Current time: T
Window: 5 minutes

     T-5m                    T
       |---------------------|
       |   Metrics in window |
       |---------------------|
              ↓
        Calculate stats:
        - count
        - sum
        - min
        - max
        - avg (sum/count)
              ↓
        Compare avg to threshold
```

## Error Handling

- All errors use `anyhow::Result` for context
- Structured logging via `tracing`
- Connection errors don't crash servers
- Channel send errors are logged but don't propagate
- Storage errors are logged with metric context

## Configuration Hot Reload

1. Config reload task runs every 30 seconds
2. Reads config file and parses alert rules
3. Sends new rules via `watch` channel
4. Alert evaluation task receives update
5. Next evaluation cycle uses new rules

No restart required for config changes.
