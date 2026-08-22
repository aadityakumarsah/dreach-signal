use std::env;
use reqwest::Client;
use serde_json::Value;
use tokio::time::{sleep, Duration};
use tokio::sync::mpsc;
use tokio::signal::ctrl_c;

#[tokio::main]
async fn main() {
    let args: Vec<String> = env::args().collect();
    // Support both --query VALUE VALUE and positional query interval
    let query = if args.len() > 2 && args[1] == "--query" {
        args[2].as_str().to_string()
    } else if args.len() > 1 {
        args[1].as_str().to_string()
    } else {
        "rust".to_string()
    };
    let interval = if args.len() > 4 && args[3] == "--interval" {
        args[4].parse::<u64>().unwrap_or(60)
    } else if args.len() > 2 {
        args[2].parse::<u64>().unwrap_or(60)
    } else {
        60u64
    };

    println!("Query: {query}");
    println!("Interval: {} seconds", interval);

    let client = Client::new();
    // 1️⃣ Get the list of new story IDs
    let ids: Vec<i32> = client
        .get("https://hacker-news.firebaseio.com/v0/newstories.json")
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();

    println!("Fetched {} story IDs from Hacker News", ids.len());

    // 2️⃣ Create a channel to send matches to a consumer
    let (tx, mut rx) = mpsc::channel(32);

    // 3️⃣ Spawn a task that receives and prints matches
    let query_clone = query.to_string();
    tokio::spawn(async move {
        while let Some(msg) = rx.recv().await {
            println!("{}", msg);
        }
    });

    // 4️⃣ Fetch details for the first 10 IDs with retry + timeout
    let mut matched = 0;
    for &id in ids.iter().take(10) {
        let url = format!("https://hacker-news.firebaseio.com/v0/item/{}.json", id);
        let mut attempt = 0;
        let mut success = false;
        while attempt < 3 && !success {
            // Race the HTTP request against a 5‑second timeout
            let response = tokio::select! {
                resp = client.get(&url).send() => resp,
                _ = sleep(Duration::from_secs(5)) => {
                    println!("TIMEOUT for id {id}, attempt {attempt}");
                    attempt += 1;
                    if attempt < 3 {
                        sleep(Duration::from_secs(1 << attempt)).await;
                        continue;
                    } else {
                        break;
                    }
                }
            };
            if let Ok(resp) = response {
                if let Ok(data) = resp.json::<Value>().await {
                    if let Some(title) = data.get("title").and_then(|t| t.as_str()) {
                        if title.to_lowercase().contains(&query_clone.to_lowercase()) {
                            let link = data.get("url").and_then(|u| u.as_str()).unwrap_or("no link");
                            let msg = format!("MATCH: {title}: {link}");
                            tx.send(msg).await.unwrap();
                            matched += 1;
                        }
                    }
                }
                success = true;
            }
        }
    }

    // 5️⃣ Drop the sender so the receiver task finishes
    drop(tx);

    // 6️⃣ Wait a tiny bit for the receiver to finish printing
    sleep(Duration::from_millis(200)).await;

    // 7️⃣ Graceful shutdown: wait for Ctrl+C
    println!("Press Ctrl+C to shut down...");
    if let Ok(_sig) = tokio::signal::ctrl_c().await {
        eprintln!("Ctrl+C received — shutting down gracefully");
    }

    println!("Checked 10 stories, {} matched your query", matched);
}