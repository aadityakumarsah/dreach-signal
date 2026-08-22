# Part 7 — mpsc channel 📡

**What I did**

1. Added `use tokio::sync::mpsc;` to import the multi‑producer, single‑consumer channel type.
2. Created `(tx, mut rx) = mpsc::channel(32)` — a channel with capacity 32 that can have many producers (here, just one) and one consumer.
3. Spawned a background task `tokio::spawn(async move { while let Some(msg) = rx.recv().await { println!("{}", msg); } })` that continuously receives messages and prints them.
4. Cloned the `query` string (`let query_clone = query.clone();`) so the closure owns its own copy.
5. On each MATCH, instead of `println!`, we `tx.send(msg).await.unwrap()` — sending the message up the channel.
6. After the fetch loop, `drop(tx)` closes the channel, causing the receiver task to exit its `while let Some(msg) = rx.recv().await` loop.
7. A short `sleep(Duration::from_millis(200)).await` gives the receiver time to finish printing before the process exits.
8. Tested: `cargo run -- rust` — no matches in the first 10 stories, so the receiver printed nothing, but the channel architecture works (no deadlock, no panic).

**Flow diagram**

```
main creates (tx, rx) channel
   │
   ▼
spawn receiver task: while let Some(msg) = rx.recv().await { println!(msg) }
   │
   ▼
for each story:
   │
   ▼
if MATCH found:
   │
   ▼
tx.send(msg).await   ← pushes message up the channel
   │
   ▼
receiver task prints the message
   │
   △
after loop: drop(tx) → channel closed → receiver exits
   │
   ▼
println!("Checked 10 stories, {} matched your query", matched)
```

**Why this matters for Dreach**

- Dreach’s unibox is fundamentally a **channel**: messages flow from AI reply generation → review queue → user inbox. This mpsc pattern mirrors that architecture exactly — multiple producer tasks (fetchers) can send matches, and the user/consumer reads them at their own pace.
- It also decouples “finding” from “displaying”, which is essential for a production service where you might have a UI, a log file, or an email notification as the consumer.

**Next step (Part 8)**

Add retry with exponential backoff on failed HTTP requests — if a story API momentarily fails, we wait 1s, then 2s, then 4s before giving up (lesson from Q26).