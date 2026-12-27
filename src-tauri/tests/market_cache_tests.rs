use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::Arc;

use poe2_overlay_lib::market_client::aggregator::HttpMarketProvider;
use poe2_overlay_lib::market_client::cache::MarketCache;
use poe2_overlay_lib::market_client::MarketService;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;

const LEAGUES_JSON: &str = r#"{"result":[{"id":"Conquerors of Wraeclast","realm":"poe2","text":"Conquerors of Wraeclast"},{"id":"Standard","realm":"poe2","text":"Standard"},{"id":"IgnoredPoe1","realm":"pc","text":"Ignored"}]}"#;

const CURRENCY_JSON: &str = r#"{
  "core": {
    "items": [
      { "id": "divine", "name": "Divine Orb", "image": "https://img/divine.webp", "category": "Currency" },
      { "id": "exalted", "name": "Exalted Orb", "image": "https://img/exalted.webp", "category": "Currency" },
      { "id": "chaos", "name": "Chaos Orb", "image": "https://img/chaos.webp", "category": "Currency" }
    ],
    "rates": { "exalted": 356.7, "chaos": 24.17 },
    "primary": "divine"
  },
  "items": [
    { "id": "exalted", "name": "Exalted Orb", "category": "Currency" },
    { "id": "chaos", "name": "Chaos Orb", "category": "Currency" },
    { "id": "alch", "name": "Orb of Alchemy", "category": "Currency" }
  ],
  "lines": [
    { "id": "exalted", "primaryValue": 0.002803, "volumePrimaryValue": 12837.0, "sparkline": { "totalChange": -5.0, "data": [0.0, -2.0, -5.0] } },
    { "id": "chaos", "primaryValue": 0.04137, "volumePrimaryValue": 6400.0, "sparkline": { "totalChange": 2.5, "data": [0.0, 1.2, 2.5] } },
    { "id": "alch", "primaryValue": 0.003573, "volumePrimaryValue": 367.7, "sparkline": { "totalChange": -1.5, "data": [0.0, -0.5, -1.5] } }
  ]
}"#;

async fn spawn_mock_server() -> (String, Arc<AtomicUsize>, Arc<AtomicBool>) {
    let listener = TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind mock server");
    let addr = listener.local_addr().expect("local addr");
    let hits = Arc::new(AtomicUsize::new(0));
    let fail_mode = Arc::new(AtomicBool::new(false));

    let hits_clone = hits.clone();
    let fail_clone = fail_mode.clone();

    tokio::spawn(async move {
        loop {
            let Ok((mut stream, _)) = listener.accept().await else {
                break;
            };
            let mut buf = [0u8; 2048];
            let Ok(read) = stream.read(&mut buf).await else {
                continue;
            };
            if read == 0 {
                continue;
            }
            let req = String::from_utf8_lossy(&buf[..read]);
            let first_line = req.lines().next().unwrap_or("");
            hits_clone.fetch_add(1, Ordering::SeqCst);

            let (status, body) = if fail_clone.load(Ordering::SeqCst) {
                ("500 Internal Server Error", r#"{"error":"boom"}"#)
            } else if first_line.contains("/api/trade2/data/leagues") {
                ("200 OK", LEAGUES_JSON)
            } else if first_line.contains("/poe2/api/economy/exchange/current/overview") {
                ("200 OK", CURRENCY_JSON)
            } else {
                ("404 Not Found", r#"{"error":"not found"}"#)
            };

            let response = format!(
                "HTTP/1.1 {status}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                body.len()
            );
            let _ = stream.write_all(response.as_bytes()).await;
        }
    });

    (format!("http://{addr}"), hits, fail_mode)
}

#[tokio::test]
async fn caches_fresh_responses_and_falls_back_to_stale_cache_on_http_500() {
    let (base_url, hits, fail_mode) = spawn_mock_server().await;
    let provider = Arc::new(HttpMarketProvider::with_endpoints(
        &format!("{base_url}/api/trade2/data/leagues"),
        &base_url,
    ));
    let cache = Arc::new(MarketCache::open_in_memory().expect("memory cache"));
    let service = MarketService::new(cache, provider);

    let leagues = service.get_leagues_at(false, 1_000).await;
    assert_eq!(leagues.len(), 2);
    assert_eq!(leagues[0].id, "Conquerors of Wraeclast");
    assert!(!leagues[0].is_stale);

    let rates = service
        .get_currency_rates_at("Conquerors of Wraeclast", 300, false, 1_000)
        .await
        .expect("fresh currency rates");
    assert!(rates.iter().any(|r| r.id == "divine" && !r.is_stale));
    assert!(rates.iter().any(|r| r.id == "exalted" && !r.is_stale));
    assert!(rates.iter().any(|r| r.id == "chaos" && !r.is_stale));
    assert!(rates.iter().any(|r| r.id == "alch" && !r.is_stale));
    assert_eq!(hits.load(Ordering::SeqCst), 2);

    // Within TTL: served from SQLite without hitting mock server again.
    let cached_rates = service
        .get_currency_rates_at("Conquerors of Wraeclast", 300, false, 1_150)
        .await
        .expect("cached rates");
    assert_eq!(cached_rates.len(), rates.len());
    assert!(!cached_rates[0].is_stale);
    assert_eq!(hits.load(Ordering::SeqCst), 2);

    // After TTL expires and upstream returns HTTP 500: return stale cache.
    fail_mode.store(true, Ordering::SeqCst);
    let stale_rates = service
        .get_currency_rates_at("Conquerors of Wraeclast", 300, false, 1_400)
        .await
        .expect("stale fallback rates");
    assert_eq!(stale_rates.len(), rates.len());
    assert!(stale_rates.iter().all(|r| r.is_stale));
    assert_eq!(hits.load(Ordering::SeqCst), 3);
}
