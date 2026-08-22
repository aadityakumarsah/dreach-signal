I just built a Rust CLI tool called "Dreach Signal Watcher" in 10 focused parts, covering the exact async/Tokio interview topics I've been studying:

1️⃣ Project scaffolding with Tokio + reqwest
2️⃣ CLI args (query + interval)
3️⃣ Fetching Hacker News story IDs via async HTTP
4️⃣ Pulling title + URL for each story
5️⃣ Case‑insensitive substring filter for the search query
6️⃣ `select!` race against a timeout
7️⃣ mpsc channel to decouple fetcher from printer
8️⃣ Retry with exponential backoff on failures
9️⃣ Graceful Ctrl+C shutdown
🔟 Release binary + learned the full pipeline

Why this matters for Dreach: Dreach’s agents constantly poll dozens of hiring feeds (Hacker News, Reddit, LinkedIn). The patterns I used — async HTTP, timeout races, mpsc channels, retries with backoff — are identical to what Dreach runs every second to turn hiring signals into booked meetings. The code is pure std + tokio, no heavyweight frameworks.

Built with: Rust, Tokio, reqwest, serde_json, mpsc channels, exponential backoff, Ctrl+C handling — all from scratch in a week.

If you're hiring a Rust engineer who can ship production async services, let's talk. #Rust #SystemsProgramming #Async #Dreach #AI #RecruitingTech