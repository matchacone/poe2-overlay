use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use reqwest::Client;
use serde::{Deserialize, Serialize};
use thiserror::Error;

use super::aggregator::USER_AGENT;
use super::cache::MarketCache;
use super::rate_limiter::{DynamicRateLimiter, RateLimitEvent};

pub const DEFAULT_TRADE2_BASE_URL: &str = "https://www.pathofexile.com";
pub const MAX_FETCH_IDS: usize = 10;
pub const STATS_CACHE_TTL_SECONDS: u64 = 86_400;
const STATS_CACHE_KEY: &str = "trade2:stat_map";
const REQUEST_TIMEOUT_SECS: u64 = 5;

#[derive(Debug, Error)]
pub enum TradeError {
    #[error("rate limited on '{0:?}'")]
    RateLimited(RateLimitEvent),
    #[error("trade network error: {0}")]
    Network(String),
    #[error("trade API returned HTTP {0}")]
    HttpStatus(u16),
    #[error("failed to decode trade response: {0}")]
    Decode(String),
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct TradeListingRaw {
    pub amount: f64,
    pub currency: String,
    pub indexed_at: String,
    pub account_name: String,
    pub whisper_available: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct TradeSearchOutput {
    pub query_id: String,
    pub trade_url: String,
    pub total_listings: u32,
    pub listings: Vec<TradeListingRaw>,
    pub rate_limit_note: Option<String>,
}

#[derive(Debug, Deserialize)]
struct TradeStatsResponse {
    result: Vec<TradeStatGroup>,
}

#[derive(Debug, Deserialize)]
struct TradeStatGroup {
    entries: Vec<TradeStatEntry>,
}

#[derive(Debug, Deserialize)]
struct TradeStatEntry {
    id: String,
    text: String,
}

#[derive(Debug, Deserialize)]
struct TradeSearchResponse {
    #[serde(default)]
    id: String,
    #[serde(default)]
    result: Vec<String>,
    #[serde(default)]
    total: u32,
}

#[derive(Debug, Deserialize)]
struct TradeFetchResponse {
    #[serde(default)]
    result: Vec<Option<TradeFetchEntry>>,
}

#[derive(Debug, Deserialize)]
struct TradeFetchEntry {
    listing: Option<TradeFetchListing>,
}

#[derive(Debug, Deserialize)]
struct TradeFetchListing {
    price: Option<TradeFetchPrice>,
    #[serde(default)]
    indexed: String,
    account: Option<TradeFetchAccount>,
    whisper: Option<String>,
}

#[derive(Debug, Deserialize)]
struct TradeFetchPrice {
    amount: f64,
    currency: String,
}

#[derive(Debug, Deserialize)]
struct TradeFetchAccount {
    #[serde(default)]
    name: String,
}

fn now_unix_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

fn now_unix_secs() -> u64 {
    now_unix_ms() / 1_000
}

fn collect_headers(headers: &reqwest::header::HeaderMap) -> HashMap<String, String> {
    let mut map = HashMap::new();
    for (name, value) in headers {
        if let Ok(val_str) = value.to_str() {
            map.insert(name.as_str().to_ascii_lowercase(), val_str.to_string());
        }
    }
    map
}

pub fn encode_league_segment(league: &str) -> String {
    let mut out = String::with_capacity(league.len());
    for byte in league.trim().bytes() {
        if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.' | b'~') {
            out.push(byte as char);
        } else {
            out.push_str(&format!("%{byte:02X}"));
        }
    }
    out
}

pub fn build_trade_url(league: &str, query_id: Option<&str>) -> String {
    let encoded_league = encode_league_segment(league);
    match query_id.filter(|id| !id.is_empty()) {
        Some(id) => format!("https://www.pathofexile.com/trade2/search/poe2/{encoded_league}/{id}"),
        None => format!("https://www.pathofexile.com/trade2/search/poe2/{encoded_league}"),
    }
}

pub struct Trade2Client {
    client: Client,
    base_url: String,
    cache: Arc<MarketCache>,
    limiter: Arc<Mutex<DynamicRateLimiter>>,
}

impl Trade2Client {
    pub fn new(cache: Arc<MarketCache>) -> Self {
        Self::with_base_url(DEFAULT_TRADE2_BASE_URL, cache)
    }

    pub fn with_base_url(base_url: &str, cache: Arc<MarketCache>) -> Self {
        let client = Client::builder()
            .user_agent(USER_AGENT)
            .timeout(Duration::from_secs(REQUEST_TIMEOUT_SECS))
            .build()
            .unwrap_or_else(|_| Client::new());

        Self {
            client,
            base_url: base_url.trim_end_matches('/').to_string(),
            cache,
            limiter: Arc::new(Mutex::new(DynamicRateLimiter::new())),
        }
    }

    pub async fn get_stat_map(&self) -> HashMap<String, String> {
        let now_secs = now_unix_secs();
        let cached = self
            .cache
            .get::<HashMap<String, String>>(STATS_CACHE_KEY, now_secs, STATS_CACHE_TTL_SECONDS)
            .ok()
            .flatten();

        if let Some((map, false)) = cached.as_ref() {
            if !map.is_empty() {
                return map.clone();
            }
        }

        let url = format!("{}/api/trade2/data/stats", self.base_url);
        let fetched = async {
            let resp = self
                .client
                .get(&url)
                .send()
                .await
                .map_err(|err| TradeError::Network(err.to_string()))?;
            if !resp.status().is_success() {
                return Err(TradeError::HttpStatus(resp.status().as_u16()));
            }
            let decoded: TradeStatsResponse = resp
                .json()
                .await
                .map_err(|err| TradeError::Decode(err.to_string()))?;

            let mut map = HashMap::new();
            for group in decoded.result {
                for entry in group.entries {
                    let key = entry.text.trim().to_ascii_lowercase();
                    map.entry(key).or_insert(entry.id);
                }
            }
            Ok::<HashMap<String, String>, TradeError>(map)
        }
        .await;

        match fetched {
            Ok(map) if !map.is_empty() => {
                if let Err(err) = self.cache.set(STATS_CACHE_KEY, &map, now_secs) {
                    tracing::warn!("failed to cache trade2 stat map: {err}");
                }
                map
            }
            _ => cached.map(|(m, _)| m).unwrap_or_default(),
        }
    }

    /// Executes a single on-demand `/search` + capped `/fetch` (max 10 listings) obeying dynamic rate limits.
    pub async fn search_and_fetch(
        &self,
        league: &str,
        query_payload: &serde_json::Value,
    ) -> Result<TradeSearchOutput, TradeError> {
        let search_bucket = "trade-search";
        let now_ms = now_unix_ms();
        {
            let mut limiter = self
                .limiter
                .lock()
                .map_err(|_| TradeError::Network("rate limiter mutex poisoned".to_string()))?;
            limiter
                .check_at(search_bucket, now_ms)
                .map_err(TradeError::RateLimited)?;
            limiter.record_request_at(search_bucket, now_ms);
        }

        let encoded_league = encode_league_segment(league);
        let search_url = format!("{}/api/trade2/search/poe2/{encoded_league}", self.base_url);
        let search_resp = self
            .client
            .post(&search_url)
            .json(query_payload)
            .send()
            .await
            .map_err(|err| TradeError::Network(err.to_string()))?;

        let search_status = search_resp.status().as_u16();
        let search_headers = collect_headers(search_resp.headers());
        let search_limit_event = self.limiter.lock().ok().and_then(|mut l| {
            l.record_response_at(search_bucket, search_status, &search_headers, now_unix_ms())
        });

        if search_status == 429 {
            let evt = search_limit_event.unwrap_or(RateLimitEvent {
                bucket: search_bucket.to_string(),
                retry_after_ms: 10_000,
                remaining: 0,
            });
            return Err(TradeError::RateLimited(evt));
        }

        if search_status >= 400 {
            return Err(TradeError::HttpStatus(search_status));
        }

        let search_body: TradeSearchResponse = search_resp
            .json()
            .await
            .map_err(|err| TradeError::Decode(err.to_string()))?;

        let trade_url = build_trade_url(league, Some(&search_body.id));
        if search_body.result.is_empty() {
            return Ok(TradeSearchOutput {
                query_id: search_body.id,
                trade_url,
                total_listings: search_body.total,
                listings: Vec::new(),
                rate_limit_note: None,
            });
        }

        let capped_ids: Vec<&str> = search_body
            .result
            .iter()
            .take(MAX_FETCH_IDS)
            .map(String::as_str)
            .collect();

        let fetch_bucket = "trade-fetch";
        let fetch_now_ms = now_unix_ms();
        {
            let mut limiter = self
                .limiter
                .lock()
                .map_err(|_| TradeError::Network("rate limiter mutex poisoned".to_string()))?;
            limiter
                .check_at(fetch_bucket, fetch_now_ms)
                .map_err(TradeError::RateLimited)?;
            limiter.record_request_at(fetch_bucket, fetch_now_ms);
        }

        let fetch_url = format!(
            "{}/api/trade2/fetch/{}?query={}&realm=poe2",
            self.base_url,
            capped_ids.join(","),
            search_body.id
        );

        let fetch_resp = self
            .client
            .get(&fetch_url)
            .send()
            .await
            .map_err(|err| TradeError::Network(err.to_string()))?;

        let fetch_status = fetch_resp.status().as_u16();
        let fetch_headers = collect_headers(fetch_resp.headers());
        let fetch_limit_event = self.limiter.lock().ok().and_then(|mut l| {
            l.record_response_at(fetch_bucket, fetch_status, &fetch_headers, now_unix_ms())
        });

        if fetch_status == 429 {
            let evt = fetch_limit_event.unwrap_or(RateLimitEvent {
                bucket: fetch_bucket.to_string(),
                retry_after_ms: 10_000,
                remaining: 0,
            });
            return Err(TradeError::RateLimited(evt));
        }

        if fetch_status >= 400 {
            return Err(TradeError::HttpStatus(fetch_status));
        }

        let fetch_body: TradeFetchResponse = fetch_resp
            .json()
            .await
            .map_err(|err| TradeError::Decode(err.to_string()))?;

        let listings = fetch_body
            .result
            .into_iter()
            .flatten()
            .filter_map(|entry| {
                let listing = entry.listing?;
                let price = listing.price?;
                if !price.amount.is_finite() || price.amount <= 0.0 {
                    return None;
                }
                Some(TradeListingRaw {
                    amount: price.amount,
                    currency: price.currency,
                    indexed_at: listing.indexed,
                    account_name: listing
                        .account
                        .map(|a| a.name)
                        .unwrap_or_else(|| "Unknown".to_string()),
                    whisper_available: listing
                        .whisper
                        .as_deref()
                        .is_some_and(|w| !w.trim().is_empty()),
                })
            })
            .collect();

        let rate_limit_note = self
            .limiter
            .lock()
            .ok()
            .and_then(|l| l.remaining(fetch_bucket))
            .map(|rem| format!("{rem} fetch requests remaining in current window"));

        Ok(TradeSearchOutput {
            query_id: search_body.id,
            trade_url,
            total_listings: search_body.total,
            listings,
            rate_limit_note,
        })
    }
}
