# Part 1 — Project scaffolding 🧱

**What I did**

1. Created a new Rust binary project `dreach_signal` at `~/Desktop/dreach_project`.
2. Initialized with `cargo init --name dreach_signal`.
3. Edited `Cargo.toml` to add two dependencies:
   - `tokio = { version = "1", features = ["full"] }` — the async runtime + scheduler.
   - `reqwest = { version = "0.12", features = ["json"] }` — async HTTP client.
4. Wrote a minimal `src/main.rs` with `#[tokio::main]` async entry point that prints a start message.
5. Built and ran `cargo run` — successfully printed `Dreach Signal Watcher starting...`.

**Flow diagram (what happens under the hood)**

```
user runs `cargo run`
       │
       ▼
Cargo reads Cargo.toml → resolves tokio + reqwest crates
       │
       ▼
Compiler links async runtime + HTTP client into binary
       │
       ▼
`#[tokio::main]` macro expands to build a Runtime, block_on your async main
       │
       ▼
Your `async fn main()` runs, prints message, runtime shuts down
```

**Why this matters for Dreach**

- Tokio gives us a multi‑threaded executor so we can run many network ops without blocking threads.
- Reqwest lets us fetch URLs asynchronously — essential for watching hiring boards every few seconds.

**Next step (Part 2)**

Add CLI argument parsing so we can pass a search query and interval from the command line.