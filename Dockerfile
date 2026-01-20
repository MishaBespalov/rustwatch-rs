# Build stage
FROM rust:1.83-bookworm AS builder

WORKDIR /app

# Install dependencies for building
RUN apt-get update && apt-get install -y \
    cmake \
    pkg-config \
    libssl-dev \
    && rm -rf /var/lib/apt/lists/*

# Copy manifests
COPY Cargo.toml Cargo.lock ./
COPY crates ./crates
COPY libs ./libs

# Build release binaries
RUN cargo build --release

# Runtime stage
FROM debian:bookworm-slim

RUN apt-get update && apt-get install -y \
    ca-certificates \
    && rm -rf /var/lib/apt/lists/*

WORKDIR /app

# Copy binaries from builder
COPY --from=builder /app/target/release/metrics-aggregator /usr/local/bin/
COPY --from=builder /app/target/release/metrics-api /usr/local/bin/
COPY --from=builder /app/target/release/metrics-agent /usr/local/bin/
COPY --from=builder /app/target/release/metrics-cli /usr/local/bin/
COPY --from=builder /app/target/release/metrics-alerter /usr/local/bin/

# Copy config
COPY config ./config

# Default command (can be overridden)
CMD ["metrics-aggregator"]
