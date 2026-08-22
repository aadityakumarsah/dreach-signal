# Part 8 — retry with exponential backoff 🔄

**What I did**

1. Added an `async fn fetch_item(...)` helper (currently unused but will be reused in future parts).
2. Wrapped each story‑fetch in a `while attempt < 3 && !success` loop — up to 3 attempts per story.
3. Inside the loop, used `tokio::select!` to race the HTTP request against a 5‑second timeout (same as Part 6).
4. On timeout: increment `attempt`, then `sleep(Duration::from_secs(1 << attempt))` for exponential backoff (2s → 4s). If still within attempts, `continue` to retry; otherwise `break` out to the next story.
5. On success: parse JSON, check query, send match via channel (as in Part 7).
6. Tested: `cargo run -- rust` completes without hanging; if a story API were slow, the loop would retry with increasing waits before skipping.

**Flow diagram**

```
for each of the first 10 IDs
   │
   ▼
attempt = 0; success = false
   │
   ▼
while attempt < 3 && !success
   │
   ▼
tokio::select!  (HTTP vs 5s timeout)
   │
   ├─ HTTP first ──► parse JSON → check query → MATCH? → send via channel
   │        │
   │        ▼
   │     success = true; break loop
   │
   └─ Timeout first ──► attempt += 1
          │
          ▼
        if attempt < 3:
            sleep(2^attempt seconds)   // 2s, then 4s
            continue   ← retry
        else:
            break   ← give up on this story
   │
   ▼
goto next ID
```

**Why this matters for Dreach**

- Real‑world APIs flicker. A transient network glitch shouldn’t kill the whole pipeline — exponential backoff gives the service time to recover while keeping latency bounded.
- This directly maps to interview question Q26 ("How do you do a retry with exponential backoff?") and is the pattern recommended for production async services.

**Next step (Part 9)**

Add graceful shutdown handling (`ctrlc` or tokio signals) so the process can be stopped with Ctrl+C without losing in‑flight matches — essential for a service that runs continuously.