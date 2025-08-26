# NATS Cluster with Rust

A Rust application demonstrating NATS messaging with a local clustered NATS server setup.

## Features

- 3-node NATS cluster with JetStream enabled
- Rust client with async publish/subscribe functionality
- Docker Compose setup for easy cluster management
- JSON message serialization/deserialization
- Structured logging with tracing

## Quick Start

1. **Start the NATS cluster:**
   ```bash
   docker-compose up -d
   ```

2. **Run the Rust client:**
   ```bash
   cargo run
   ```

3. **Monitor cluster status:**
   ```bash
   # View logs
   docker-compose logs -f
   
   # Check HTTP monitoring endpoints
   curl http://localhost:8222/varz
   curl http://localhost:8223/varz  
   curl http://localhost:8224/varz
   ```

## NATS Cluster Architecture

The cluster consists of 3 NATS servers:
- **nats-server-1**: Primary node (port 4222, monitoring 8222)
- **nats-server-2**: Secondary node (port 4223, monitoring 8223)
- **nats-server-3**: Tertiary node (port 4224, monitoring 8224)

All nodes are clustered together and support:
- Core NATS messaging
- JetStream persistence
- HTTP monitoring interface

## Dependencies

- **async-nats**: NATS client library
- **tokio**: Async runtime
- **serde/serde_json**: Message serialization
- **tracing**: Structured logging
- **anyhow**: Error handling

## Development

```bash
# Format code
cargo fmt

# Run linter
cargo clippy

# Run tests
cargo test

# Build release
cargo build --release
```

## Cleanup

```bash
docker-compose down -v
```