# Part 5 — Filter titles by query 🔎

**What I did**

1. Added a case‑insensitive substring check: `title.to_lowercase().contains(&query.to_lowercase())`.
2. Only when the title contains the query do we print `MATCH: {title}: {link}` and increment `matched`.
3. After the loop, print a summary: `Checked 10 stories, {} matched your query`.
4. Tested with `cargo run -- rust` — no "rust" stories appeared in the first 10 Hacker News items (expected, since the sample was mixed topics).

**Flow diagram**

```
for each of the first 10 stories
   │
   ▼
fetch title + URL from JSON
   │
   ▼
title.to_lowercase() contains query.to_lowercase() ?
   │
   ├─ NO ──► skip this story
   │        │
   │        ▼
   │     continue loop
   │
   └─ YES ──► println!("MATCH: {title}: {link}")
                │
                ▼
                matched += 1
                     │
                     ▼
after loop: println!("Checked 10 stories, {} matched your query", matched)
```

**Why this matters for Dreach**

- Every lead Dreach surfaces must be filtered by the user's criteria (role, company, location). This pattern — fetch → check substring → surface match — is the same logic behind their "describe who you want in plain English" campaign search.
- Case‑insensitive matching mirrors how Dreach normalises company names and job titles so "Senior Rust Engineer" and "rust engineer senior" both work.

**Next step (Part 6)**

Introduce `select!` to race the HTTP fetches against a timeout — if a story API hangs, we move on after N seconds (lesson from Q25).