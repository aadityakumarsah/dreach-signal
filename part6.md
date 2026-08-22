# Part 6 — `select!` with timeout 🏎️

**What I did**

1. Added `use tokio::time::{sleep, Duration};` to import the timeout utilities.
2. Wrapped each HTTP fetch in `tokio::select! { resp = client.get(&url).send() | _ = sleep(Duration::from_secs(5)) }`.
3. If the HTTP response arrives first, we proceed to parse JSON and check the query (same as Part 5).
4. If the 5‑second timer fires first, we print `TIMEOUT for id {id}, skipping` and `continue` to the next story — the request is cancelled.
5. Tested: `cargo run -- rust` completed without timeout messages, meaning all 10 stories responded within 5 seconds.

**Flow diagram**

```
for each of the first 10 IDs
   │
   ▼
tokio::select!
   │
   ├─ HTTP response first ──► parse JSON → check query → maybe MATCH
   │        │
   │        ▼
   │     continue loop (next id)
   │
   └─ Timeout first ──────► println!("TIMEOUT for id {id}, skipping")
                          │
                          ▼
                          continue loop (next id)
```

**Why this matters for Dreach**

- Dreach agents constantly poll many feeds (Hacker News, Reddit, career sites). A slow API shouldn’t block the whole pipeline — `select!` lets you set a per‑request deadline and move on.
- This maps directly to interview question Q25 ("How do you add a timeout to a network call?") and is the pattern used in production async services.

**Next step (Part 7)**

Add an `mpsc` channel so found matches are sent to a separate consumer (e.g., a printer or UI) instead of printing directly in the fetcher loop — mirroring Dreach’s "Inbox" architecture.