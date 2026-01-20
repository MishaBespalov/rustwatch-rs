# Wire Protocol

## Overview

metrics-rs uses a simple length-prefixed binary protocol for internal TCP communication between components. Messages are serialized using MessagePack for efficiency.

## Frame Format

```
+----------------+---------------------------+
| Length (4B)    | Payload (N bytes)         |
+----------------+---------------------------+
  u32 big-endian   MessagePack encoded data
```

### Reading a Frame

1. Read 4 bytes as big-endian u32 to get payload length
2. Allocate buffer of that size
3. Read exactly that many bytes
4. Deserialize MessagePack payload

### Writing a Frame

1. Serialize data to MessagePack bytes
2. Write length as 4-byte big-endian u32
3. Write payload bytes

## Implementation

```rust
// protocol.rs

pub async fn read_frame<T, R>(reader: &mut R) -> Result<T>
where
    T: DeserializeOwned,
    R: AsyncRead + Unpin,
{
    let mut len_buf = [0u8; 4];
    reader.read_exact(&mut len_buf).await?;
    let len = u32::from_be_bytes(len_buf) as usize;

    let mut buf = vec![0u8; len];
    reader.read_exact(&mut buf).await?;

    Ok(rmp_serde::from_slice(&buf)?)
}

pub async fn write_frame<T, W>(writer: &mut W, value: &T) -> Result<()>
where
    T: Serialize,
    W: AsyncWrite + Unpin,
{
    let buf = rmp_serde::to_vec(value)?;
    let len = buf.len() as u32;

    writer.write_all(&len.to_be_bytes()).await?;
    writer.write_all(&buf).await?;
    writer.flush().await?;

    Ok(())
}
```

## Message Types

### Agent -> Aggregator (Port 9000)

**Metric**
```rust
struct Metric {
    name: String,
    host: String,
    value: f64,
    timestamp: i64,
    tags: HashMap<String, String>,
}
```

Example MessagePack (conceptual):
```
{
  "name": "cpu.usage",
  "host": "server-1",
  "value": 45.2,
  "timestamp": 1705123456789,
  "tags": {"core": "0"}
}
```

### Aggregator -> Alert Subscribers (Port 9001)

**Alert**
```rust
struct Alert {
    id: Uuid,
    rule_name: String,
    metric_name: String,
    host: String,
    value: f64,
    threshold: f64,
    triggered_at: i64,
    severity: Severity,
}
```

### Query Protocol (Port 9002)

**Request:**
```rust
enum QueryRequests {
    GetMetrics {
        name: String,
        host: String,
        start: i64,
        end: i64,
    },
}
```

**Response:**
```rust
enum QueryResponse {
    Metrics(Vec<Metric>),
    Error(String),
}
```

### Metrics Stream (Port 9003)

Same as Agent -> Aggregator: individual `Metric` frames streamed continuously.

## Connection Patterns

### Agent -> Aggregator

```
Agent                          Aggregator
  |                                |
  |-------- TCP Connect ---------->|
  |                                |
  |-------- Metric Frame --------->|
  |-------- Metric Frame --------->|
  |-------- Metric Frame --------->|
  |            ...                 |
  |                                |
  |<------- Connection Close ------|
```

- Agents send metrics continuously
- No acknowledgment (fire-and-forget)
- Agent handles reconnection on disconnect

### Query Client -> Aggregator

```
Client                         Aggregator
  |                                |
  |-------- TCP Connect ---------->|
  |                                |
  |-------- QueryRequest --------->|
  |<------- QueryResponse ---------|
  |                                |
  |-------- QueryRequest --------->|
  |<------- QueryResponse ---------|
  |            ...                 |
```

- Request-response pattern
- Multiple queries per connection
- Connection kept alive for efficiency

### Alert/Metrics Streaming

```
Subscriber                     Aggregator
  |                                |
  |-------- TCP Connect ---------->|
  |                                |
  |<------- Alert/Metric Frame ----|
  |<------- Alert/Metric Frame ----|
  |<------- Alert/Metric Frame ----|
  |            ...                 |
```

- Server pushes frames as events occur
- Subscriber reads continuously
- Connection closed on error or shutdown

## WebSocket Bridge (API)

The API server bridges TCP streams to WebSocket for web clients:

```
WebSocket Client          API Server          Aggregator
      |                       |                    |
      |--- WS Connect ------->|                    |
      |                       |--- TCP Connect --->|
      |                       |                    |
      |                       |<-- MessagePack ----|
      |<-- JSON Text ---------|                    |
      |                       |                    |
      |                       |<-- MessagePack ----|
      |<-- JSON Text ---------|                    |
```

- MessagePack from TCP is converted to JSON for WebSocket
- More human-readable and web-friendly
- Slightly larger payload size (acceptable for streaming)

## Error Handling

- EOF on read: Connection closed gracefully
- Read error: Log and close connection
- Write error: Log and close connection
- Deserialization error: Log and close (protocol violation)

Servers never crash on individual connection errors.

## Size Limits

- Maximum frame size: 16 MB (practical limit)
- Typical metric frame: ~100-200 bytes
- Typical alert frame: ~300-500 bytes
- Typical query response: varies (bounded by time range)

## Why MessagePack?

1. **Compact**: Smaller than JSON, faster to parse
2. **Schema-less**: Easy evolution of message types
3. **Rust support**: Excellent `rmp-serde` crate
4. **Self-describing**: No separate schema files needed
5. **Binary-safe**: Handles any byte sequence in strings
