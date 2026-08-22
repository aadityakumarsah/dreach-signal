# Part 3 — Hacker News API fetch 🌐

**What I did**

1. Added `use reqwest::Client;` to import the async HTTP client.
2. Created a `Client::new()` instance — the reusable handle for all requests.
3. Sent a GET request to `https://hacker-news.firebaseio.com/v0/newstories.json` (the official API that lists every new story ID).
4. Called `.send().await` to get the response, then `.json().await` to parse the JSON body into a `Vec<i32>` of story IDs.
5. Printed the count: **500 story IDs** fetched in under a second.

**Flow diagram**

```
start
   │
   ▼
Client::new() → reusable async HTTP handle
   │
   ▼
GET https://hacker-news.firebaseio.com/v0/newstories.json
   │
   ▼
.send().await → HTTP response object
   │
   ▼
.json().await → deserialize JSON → Vec<i32> of story IDs
   │
   ▼
println!("Fetched {} story IDs", ids.len())
   │
   △ program continues (next part will filter titles)
```

**Why this matters for Dreach**

- Dreach’s agents constantly scrape many feeds (Hacker News, Reddit, LinkedIn). This pattern — fire‑off an async HTTP request, parse JSON, get a list — is the core building block.
- The `Client` is connection‑pooled, so thousands of requests share the same TCP socket — exactly the “thousands of tasks on one thread” model from Q20‑Q21.

**Next step (Part 4)**

Fetch the **details** (title + URL) for the first N story IDs, so we can scan their titles for our query.