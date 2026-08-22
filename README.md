# Dreach Signal Watcher

A 10-part Rust CLI tool that watches hiring signals (Hacker News) and emails me when a role matching my query appears. Built while studying for Dreach interview questions — covers async/await, Tokio, `select!`, mpsc channels, retries with backoff, timeout handling, and graceful shutdown.

## Quick start

```bash
# clone
git clone https://github.com/yourusername/dreach_signal.git
cd dreach_signal

# run
cargo run -- --query rust --interval 30
```

Or use the prebuilt binary:

```bash
./target/release/dreach_signal --query rust --interval 30
```

## What it does

1. Fetches the latest story IDs from Hacker News (`https://hacker-news.firebaseio.com/v0/newstories.json`)
2. For each of the first 10 stories, fetches its title + URL
3. Case‑insensitive substring match against a search query
4. Prints matches, with timeout, retry, and channel‑based output

## Built with

- Rust 2024 edition
- Tokio (async runtime, scheduler, time, sync)
- reqwest (async HTTP client)
- serde_json (JSON parsing)
- tokio::sync::mpsc (channel architecture)
- Exponential backoff on failures
- tokio::signal::ctrl_c (graceful shutdown)

## License

MIT