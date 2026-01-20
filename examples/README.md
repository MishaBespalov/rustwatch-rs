# Docker Compose Demo

This directory contains a Docker Compose configuration to run the full metrics-rs stack.

## Services

- **aggregator**: Central metrics processing hub
- **api**: HTTP/WebSocket API server
- **agent-1, agent-2**: Two sample metric collection agents
- **alerter**: Alert notification service

## Quick Start

```bash
# Build and start all services
docker-compose up --build

# Or run in background
docker-compose up -d --build

# View logs
docker-compose logs -f

# Stop all services
docker-compose down
```

## Accessing the System

Once running:

- **API Server**: http://localhost:42069
  - Health check: `curl http://localhost:42069/health`
  - Query metrics: `curl "http://localhost:42069/metrics/cpu.usage/agent-1?start=0&end=9999999999999"`

- **WebSocket Streams**:
  - Metrics: `ws://localhost:42069/ws/metrics`
  - Alerts: `ws://localhost:42069/ws/alerts`

## Using the CLI

You can use the CLI from your host machine (if built locally):

```bash
# Stream live metrics
./target/release/metrics-cli tail metrics

# Stream alerts
./target/release/metrics-cli tail alerts

# Query historical metrics
./target/release/metrics-cli query cpu.usage --host agent-1 --last 5m
```

Or run the CLI in a container:

```bash
docker-compose run --rm api metrics-cli tail metrics
```

## Ports

| Port | Service | Description |
|------|---------|-------------|
| 9000 | aggregator | Metric ingestion (internal) |
| 9001 | aggregator | Alert stream (internal) |
| 9002 | aggregator | Query server (internal) |
| 9003 | aggregator | Metrics stream (internal) |
| 42069 | api | HTTP/WebSocket API (external) |

## Configuration

Modify `../config/aggregator.example.toml` to change alert rules. The aggregator will hot-reload the configuration every 30 seconds.

## Cleanup

```bash
# Stop and remove containers
docker-compose down

# Also remove volumes (deletes stored metrics)
docker-compose down -v
```
