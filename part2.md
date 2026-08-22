# Part 2 — CLI argument parsing 🛠️

**What I did**

1. Added `use std::env;` to import the arguments module.
2. In `main()`, collected `env::args()` into a vector.
3. Extracted the first custom argument (`args.get(1)`) as the search `query`, defaulting to `"rust"`.
4. Extracted the second argument as `interval` in seconds, parsed as `u64`, defaulting to `60`.
5. Printed the parsed values to confirm they work.
6. Tested: `cargo run -- rust 30` outputs `Query: rust` and `Interval: 30 seconds`.

**Flow diagram**

```
process starts
       │
   args: Vec<String> = env::args()
       │
   query = args[1] or "rust"
   interval = args[2] parsed u64 or 60
       │
   println!("Query: {query}")
   println!("Interval: {} seconds", interval)
       │
   program continues (next part will use these values)
```

**Why this matters for Dreach**

- Recruiters need to customize what they're watching for ("rust", "python", "go") and how often ("every 30s", "every 5m").
- Passing CLI args mirrors how Dreach lets users set search criteria in plain English.

**Next step (Part 3)**

Fetch the Hacker News newstories API to get a list of new story IDs — the source of headlines we'll scan.