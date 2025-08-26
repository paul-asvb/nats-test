# Claude Configuration

## Project Commands

- **Build**: `cargo build`
- **Run**: `cargo run`
- **Test**: `cargo test`
- **Check**: `cargo check`
- **Lint**: `cargo clippy`
- **Format**: `cargo fmt`

## Development Setup

Start the NATS cluster:
```bash
docker-compose up -d
```

Stop the NATS cluster:
```bash
docker-compose down
```

View NATS cluster logs:
```bash
docker-compose logs -f
```

## NATS Cluster Information

- **Node 1**: `nats://localhost:4222` (HTTP monitoring: http://localhost:8222)
- **Node 2**: `nats://localhost:4223` (HTTP monitoring: http://localhost:8223)  
- **Node 3**: `nats://localhost:4224` (HTTP monitoring: http://localhost:8224)

## Testing

Run the Rust client to test the NATS cluster:
```bash
cargo run
```

The client will publish messages and subscribe to them simultaneously.