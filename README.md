# GIP Protocol v2.0 (High-Performance Async Implementation)

A production-ready, async Rust implementation of the Global Instant Payments (GIP) protocol.

## Features
- **Cryptography**: Ed25519 digital signatures for strong non-repudiation.
- **High Concurrency**: Built on `tokio` for handling thousands of concurrent requests.
- **Persistence**: SQLite (via `sqlx`) for durable transaction logging and audit trails.
- **Scalability**: Designed with stateless validation logic and connection pooling.

## Architecture

| Module | Description |
|--------|-------------|
| `crypto` | Ed25519 Key generation, Signing, and Verification. |
| `persistence` | Async SQLite layer with connection pooling. |
| `bank` | Institutional logic (Sign Intent, Validate Receiver). |
| `network` | Protocol coordinator (Verify Dual Signatures, Issue Finality). |
| `main` | High-TPS Stress Test Simulation. |

## Quick Start

### 1. Run Stress Test Simulation
Launch a high-concurrency simulation (50 concurrent workers, 1000 transactions).
```bash
cargo run --release
```
*Note: Using `--release` is recommended for accurate performance metrics.*

### 2. Run Tests
```bash
cargo test
```

### 3. Database
The system automatically creates `gip.db` (SQLite) in the root directory.
You can inspect it:
```bash
sqlite3 gip.db "SELECT * FROM transactions LIMIT 5;"
```

## Protocol Flow (v2)
1. **PayIntent**: Sender Bank locks funds & signs `(TxID + Details)`.
2. **PayAccept**: Receiver Bank verifies sender signature & signs `(TxID + Receiver)`.
3. **PayFinal**: Network verifies BOTH signatures, logs to DB, and signs `(TxID + FINAL)`.

## Performance
- **Throughput**: Capable of 1000+ TPS on standard hardware (dependent on SQLite IO).
- **Latency**: Sub-millisecond processing overhead (excluding disk IO).
