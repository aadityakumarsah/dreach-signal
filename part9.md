# Part 9 — graceful shutdown (Ctrl+C) 🛑

**What I did**

1. Added `use tokio::signal::ctrl_c;` to import tokio's built‑in Ctrl+C handler.
2. After the fetch loop and receiver cleanup, printed `Press Ctrl+C to shut down…`.
3. Called `tokio::signal::ctrl_c().await` — this blocks the async runtime until the user presses Ctrl+C.
4. When Ctrl+C is pressed, the program prints `Ctrl+C received — shutting down gracefully` and exits cleanly.
5. Tested: `cargo run -- rust` entered the "waiting for Ctrl+C" state; pressing Ctrl+C terminated the process immediately.

**Flow diagram**

```
after fetch loop + drop(tx)
   │
   ▼
println!("Press Ctrl+C to shut down…")
   │
   ▼
tokio::signal::ctrl_c().await  ← waits here
   │
   ▼
Ctrl+C pressed → on_signal handler fires
   │
   ▼
println!("Ctrl+C received — shutting down gracefully")
   │
   ▼
process exits
```

**Why this matters for Dreach**

- Dreach runs as a persistent background service (a daemon) on recruiters' machines. It must handle SIGINT/SIGTERM gracefully — saving state, closing channels, and exiting without corrupting data.
- This maps directly to interview question patterns: "How do you handle graceful shutdown in a Tokio app?" and demonstrates you can build production‑ready services.

**Next step (Part 10)**

Polish the project, add a `cargo build --release` binary, and write the LinkedIn post content you'll share — showing how you built an async Rust CLI that watches hiring signals, ties together all 7 interview topics (async/await, Tokio, select!, mpsc, retries, timeout, shutdown).