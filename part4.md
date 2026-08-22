# Part 4 — Fetch story details (title + URL) 📖

**What I did**

1. Limited the ID loop to the first 10 story IDs with `ids.iter().take(10)`.
2. For each ID, constructed the item API URL: `https://hacker-news.firebaseio.com/v0/item/{id}.json`.
3. Sent a GET request, then `resp.json::<Value>().await` to deserialize into a `serde_json::Value`.
4. Extracted `title` and `url` from the JSON, printing them in the format `title: link`.
5. Counted and printed how many details were fetched (10 in this run).

**Flow diagram**

```
for each of the first 10 IDs
   │
   ▼
construct item API URL
   │
   ▼
GET request → resp
   │
   ▼
resp.json::<Value>().await → JSON object
   │
   ▼
data.get("title").and_then(|t| t.as_str()) → title string
   │
   ▼
data.get("url").and_then(|u| u.as_str()) → link string
   │
   ▼
println!("{}: {}", title, link)
   │
   △ fetched count incremented
   │
   △ after loop: println!("Fetched {} story details", fetched)
```

**Why this matters for Dreach**

- Dreach agents need to pull details (title, description, from) for each lead they find. This pattern — fetch ID list → fetch each item — mirrors how they'd retrieve full job posts from a career API.
- Using `serde_json::Value` gives a generic tree you can walk without defining a struct for every API response — perfect for a product where endpoints may change.

**Next step (Part 5)**

Filter these titles for the user's search `query` (e.g., "rust") — case‑insensitive substring check — and only print matches.