use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use poe2_overlay_lib::market_client::cache::MarketCache;
use poe2_overlay_lib::market_client::rate_limiter::{
    parse_rule_triplets, parse_state_triplets, DynamicRateLimiter,
};
use poe2_overlay_lib::market_client::trade2::{Trade2Client, TradeError, MAX_FETCH_IDS};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;

#[test]
fn parses_multi_window_rules_and_prevents_burst_violations() {
    let rules = parse_rule_triplets("2:10:60,5:60:300");
    assert_eq!(rules.len(), 2);
    assert_eq!(rules[0].max_hits, 2);
    assert_eq!(rules[0].period_secs, 10);
    assert_eq!(rules[0].penalty_secs, 60);
    assert_eq!(rules[1].max_hits, 5);

    let states = parse_state_triplets("2:10:0,3:60:0");
    assert_eq!(states.len(), 2);
    assert_eq!(states[0].current_hits, 2);

    let mut limiter = DynamicRateLimiter::new();
    let mut headers = HashMap::new();
    headers.insert("X-Rate-Limit-Rules".to_string(), "Ip".to_string());
    headers.insert("X-Rate-Limit-Ip".to_string(), "2:10:60".to_string());
    headers.insert("X-Rate-Limit-Ip-State".to_string(), "1:10:0".to_string());

    limiter.record_request_at("trade-search", 1_000);
    assert!(limiter
        .record_response_at("trade-search", 200, &headers, 1_050)
        .is_none());
    assert_eq!(limiter.remaining("trade-search"), Some(1));

    // Second request allowed within 2:10 rule.
    assert!(limiter.check_at("trade-search", 2_000).is_ok());
    limiter.record_request_at("trade-search", 2_000);

    // Third request within 10s must be blocked before sending.
    let err = limiter
        .check_at("trade-search", 3_000)
        .expect_err("must throttle third burst request");
    assert!(err.retry_after_ms >= 7_000);
    assert_eq!(err.remaining, 0);

    // Once the first request ages out of the 10s window, allowed again.
    assert!(limiter.check_at("trade-search", 11_001).is_ok());
}

#[test]
fn honors_429_retry_after_header_backoff() {
    let mut limiter = DynamicRateLimiter::new();
    let mut headers = HashMap::new();
    headers.insert("Retry-After".to_string(), "15".to_string());

    let evt = limiter
        .record_response_at("trade-search", 429, &headers, 5_000)
        .expect("429 must return RateLimitEvent");
    assert_eq!(evt.retry_after_ms, 15_000);

    let blocked = limiter
        .check_at("trade-search", 10_000)
        .expect_err("still within Retry-After");
    assert_eq!(blocked.retry_after_ms, 10_000);
    assert!(limiter.check_at("trade-search", 20_001).is_ok());
}

async fn spawn_trade_mock(
    return_429: bool,
) -> (
    String,
    Arc<AtomicUsize>,
    Arc<Mutex<Vec<String>>>,
    Arc<AtomicBool>,
) {
    let listener = TcpListener::bind("127.0.0.1:0").await.expect("bind");
    let addr = listener.local_addr().expect("addr");
    let hits = Arc::new(AtomicUsize::new(0));
    let seen_paths = Arc::new(Mutex::new(Vec::new()));
    let saw_user_agent = Arc::new(AtomicBool::new(false));

    let hits_c = hits.clone();
    let paths_c = seen_paths.clone();
    let ua_c = saw_user_agent.clone();

    tokio::spawn(async move {
        loop {
            let Ok((mut stream, _)) = listener.accept().await else {
                break;
            };
            let mut buf = [0u8; 4096];
            let Ok(n) = stream.read(&mut buf).await else {
                continue;
            };
            if n == 0 {
                continue;
            }
            let req = String::from_utf8_lossy(&buf[..n]).to_string();
            let first_line = req.lines().next().unwrap_or("").to_string();
            if req
                .to_ascii_lowercase()
                .contains("user-agent: poe2-overlay/")
            {
                ua_c.store(true, Ordering::SeqCst);
            }
            hits_c.fetch_add(1, Ordering::SeqCst);
            if let Ok(mut g) = paths_c.lock() {
                g.push(first_line.clone());
            }

            let resp = if return_429 {
                let body = r#"{"error":{"code":3,"message":"Rate limit exceeded"}}"#;
                format!(
                    "HTTP/1.1 429 Too Many Requests\r\nContent-Type: application/json\r\nRetry-After: 12\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                    body.len()
                )
            } else if first_line.starts_with("POST /api/trade2/search/poe2/") {
                let ids: Vec<String> = (1..=15).map(|i| format!("\"id{i}\"")).collect();
                let body = format!(
                    "{{\"id\":\"q123\",\"result\":[{}],\"total\":15}}",
                    ids.join(",")
                );
                format!(
                    "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nX-Rate-Limit-Rules: Ip\r\nX-Rate-Limit-Ip: 5:10:60\r\nX-Rate-Limit-Ip-State: 1:10:0\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                    body.len()
                )
            } else if first_line.starts_with("GET /api/trade2/fetch/") {
                let body = r#"{
                    "result": [
                        {
                            "listing": {
                                "price": { "amount": 45, "currency": "exalted" },
                                "indexed": "2026-12-27T09:00:00Z",
                                "account": { "name": "ExileOne" },
                                "whisper": "@ExileOne Hi"
                            }
                        }
                    ]
                }"#;
                format!(
                    "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nX-Rate-Limit-Rules: Ip\r\nX-Rate-Limit-Ip: 6:4:60\r\nX-Rate-Limit-Ip-State: 1:4:0\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                    body.len()
                )
            } else {
                "HTTP/1.1 404 Not Found\r\nContent-Length: 2\r\nConnection: close\r\n\r\n{}"
                    .to_string()
            };

            let _ = stream.write_all(resp.as_bytes()).await;
        }
    });

    (format!("http://{addr}"), hits, seen_paths, saw_user_agent)
}

#[tokio::test]
async fn caps_fetch_to_ten_ids_and_sends_polite_user_agent() {
    let (base_url, hits, paths, saw_ua) = spawn_trade_mock(false).await;
    let cache = Arc::new(MarketCache::open_in_memory().expect("cache"));
    let client = Trade2Client::with_base_url(&base_url, cache);

    let out = client
        .search_and_fetch("Standard", &serde_json::json!({"query":{}}))
        .await
        .expect("search and fetch");

    assert!(saw_ua.load(Ordering::SeqCst));
    assert_eq!(hits.load(Ordering::SeqCst), 2);
    assert_eq!(out.query_id, "q123");
    assert_eq!(out.total_listings, 15);
    assert_eq!(out.listings.len(), 1);
    assert_eq!(out.listings[0].account_name, "ExileOne");

    let recorded = paths.lock().expect("paths lock");
    let fetch_line = recorded
        .iter()
        .find(|l| l.starts_with("GET /api/trade2/fetch/"))
        .expect("fetch path");
    let id_segment = fetch_line
        .strip_prefix("GET /api/trade2/fetch/")
        .unwrap()
        .split('?')
        .next()
        .unwrap();
    let count = id_segment.split(',').count();
    assert_eq!(count, MAX_FETCH_IDS);
}

#[tokio::test]
async fn returns_rate_limited_on_429_without_retrying() {
    let (base_url, hits, _, _) = spawn_trade_mock(true).await;
    let cache = Arc::new(MarketCache::open_in_memory().expect("cache"));
    let client = Trade2Client::with_base_url(&base_url, cache);

    let err = client
        .search_and_fetch("Standard", &serde_json::json!({"query":{}}))
        .await
        .expect_err("429 must fail cleanly");

    match err {
        TradeError::RateLimited(evt) => {
            assert_eq!(evt.retry_after_ms, 12_000);
        }
        other => panic!("expected RateLimited, got {other:?}"),
    }
    assert_eq!(hits.load(Ordering::SeqCst), 1);
}
