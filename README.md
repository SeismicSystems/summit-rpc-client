# Summit RPC Client

A command-line tool for interacting with a Summit node's RPC endpoint.

## Installation

```bash
cargo build --release
```

## Usage

### Get Checkpoint

Fetch and save a checkpoint from the RPC endpoint:

```bash
./target/release/summit-rpc-client get-checkpoint \
  --url "http://localhost:3030" \
  --output "./checkpoint.bin"
```

**Arguments:**
- `--url`: Base URL (e.g., `http://localhost:3030` or `localhost:3030`)
- `--output`: Output file path to save the checkpoint

### Get Latest Height

Query the latest height from the RPC endpoint:

```bash
./target/release/summit-rpc-client get-latest-height \
  --url "http://localhost:3030"
```

**Arguments:**
- `--url`: Base URL (e.g., `http://localhost:3030` or `localhost:3030`)

## Examples

Fetch a checkpoint from node 0 and save it:

```bash
./target/release/summit-rpc-client get-checkpoint \
  --url "http://localhost:3030" \
  --output "./my-checkpoint.bin"
```

Then use it to start a new node:

```bash
./target/release/summit run \
  --checkpoint-path "./my-checkpoint.bin" \
  [OTHER_OPTIONS]
```

Check the latest height of node 0:

```bash
./target/release/summit-rpc-client get-latest-height --url "http://localhost:3030"
```

