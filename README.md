# Rust CLI Tools

Collection of command-line tools built with Rust.

## Tools

### hasher
Calculate SHA-256 hash of files or stdin.
```bash
cargo run --bin hasher -- file1.txt file2.txt
echo "hello" | cargo run --bin hasher
```

### jsonf
Format and colorize JSON input.
```bash
cat data.json | cargo run --bin jsonf
curl -s api.example.com | cargo run --bin jsonf --compact
```

### portscan
Scan TCP ports on a host.
```bash
cargo run --bin portscan -- localhost --ports 80-443
```

## Stack
- Rust (edition 2021)
- clap 3.2 (CLI parsing)
- serde/serde_json (JSON)
- sha2 (hashing)
- tokio (async runtime)

## Build
```bash
cargo build --release
```
