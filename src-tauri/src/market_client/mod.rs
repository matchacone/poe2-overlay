pub mod aggregator;
pub mod cache;
pub mod rate_limiter;
pub mod trade2;

use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};
use thiserror::Error;

use self::aggregator::offline_fallback_leagues;
use self::cache::MarketCache;

pub const LEAGUES_TTL_SECONDS: u64 = 3_600;
const LEAGUES_CACHE_KEY: &str = "leagues:poe2";

#[derive(Debug, Error)]
pub enum MarketError {
    #[error("network request failed: {0}")]
    Network(String),
    #[error("unexpected HTTP status {0}")]
    HttpStatus(u16),
    #[error("failed to decode market payload: {0}")]
    Decode(String),
    #[error("cache error: {0}")]
    Cache(String),
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct LeagueInfo {
    pub id: String,
    pub text: String,
    pub realm: String,
    pub is_stale: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct CurrencyRate {
    pub id: String,
    pub name: String,
    pub icon_url: Option<String>,
    pub category: String,
    pub exalted_value: f64,
    pub divine_value: f64,
    pub change_7d_pct: f64,
    pub sparkline_7d: Vec<f64>,
    pub liquidity: Option<f64>,
    pub updated_at: String,
    pub source: String,
    pub is_stale: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct UniqueRate {
    pub id: String,
    pub name: String,
    pub icon_url: Option<String>,
    pub category: String,
    pub exalted_value: f64,
    pub divine_value: f64,
    pub change_7d_pct: f64,
    pub sparkline_7d: Vec<f64>,
    pub liquidity: Option<f64>,
    pub updated_at: String,
    pub source: String,
    pub is_stale: bool,
}

pub type ProviderFuture<'a, T> = Pin<Box<dyn Future<Output = Result<T, MarketError>> + Send + 'a>>;

pub trait MarketDataProvider: Send + Sync {
    fn fetch_leagues(&self) -> ProviderFuture<'_, Vec<LeagueInfo>>;
    fn fetch_currency_rates<'a>(&'a self, league: &'a str)
        -> ProviderFuture<'a, Vec<CurrencyRate>>;
    fn fetch_unique_rates<'a>(&'a self, league: &'a str) -> ProviderFuture<'a, Vec<UniqueRate>>;
}

fn now_unix_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

pub struct MarketService {
    cache: Arc<MarketCache>,
    provider: Arc<dyn MarketDataProvider>,
}

impl MarketService {
    pub fn new(cache: Arc<MarketCache>, provider: Arc<dyn MarketDataProvider>) -> Self {
        Self { cache, provider }
    }

    pub async fn get_leagues(&self, force_refresh: bool) -> Vec<LeagueInfo> {
        self.get_leagues_at(force_refresh, now_unix_secs()).await
    }

    pub async fn get_leagues_at(&self, force_refresh: bool, now_unix: u64) -> Vec<LeagueInfo> {
        let cached = self
            .cache
            .get::<Vec<LeagueInfo>>(LEAGUES_CACHE_KEY, now_unix, LEAGUES_TTL_SECONDS)
            .ok()
            .flatten();

        if !force_refresh {
            if let Some((leagues, false)) = cached.as_ref() {
                if !leagues.is_empty() {
                    return leagues.clone();
                }
            }
        }

        match self.provider.fetch_leagues().await {
            Ok(leagues) if !leagues.is_empty() => {
                if let Err(err) = self.cache.set(LEAGUES_CACHE_KEY, &leagues, now_unix) {
                    tracing::warn!("failed to cache leagues: {err}");
                }
                leagues
            }
            Ok(_) | Err(_) => {
                if let Some((mut leagues, _)) = cached {
                    if !leagues.is_empty() {
                        for league in &mut leagues {
                            league.is_stale = true;
                        }
                        return leagues;
                    }
                }
                offline_fallback_leagues()
            }
        }
    }

    pub async fn get_currency_rates(
        &self,
        league: &str,
        ttl_secs: u64,
        force_refresh: bool,
    ) -> Result<Vec<CurrencyRate>, MarketError> {
        self.get_currency_rates_at(league, ttl_secs, force_refresh, now_unix_secs())
            .await
    }

    pub async fn get_currency_rates_at(
        &self,
        league: &str,
        ttl_secs: u64,
        force_refresh: bool,
        now_unix: u64,
    ) -> Result<Vec<CurrencyRate>, MarketError> {
        let cache_key = format!("currency:{}", league.trim().to_ascii_lowercase());
        let cached = self
            .cache
            .get::<Vec<CurrencyRate>>(&cache_key, now_unix, ttl_secs)
            .ok()
            .flatten();

        if !force_refresh {
            if let Some((rates, false)) = cached.as_ref() {
                if !rates.is_empty() {
                    return Ok(rates.clone());
                }
            }
        }

        match self.provider.fetch_currency_rates(league).await {
            Ok(rates) if !rates.is_empty() => {
                if let Err(err) = self.cache.set(&cache_key, &rates, now_unix) {
                    tracing::warn!("failed to cache currency rates: {err}");
                }
                Ok(rates)
            }
            Ok(_) => {
                if let Some((mut rates, _)) = cached {
                    for rate in &mut rates {
                        rate.is_stale = true;
                    }
                    return Ok(rates);
                }
                Ok(Vec::new())
            }
            Err(err) => {
                tracing::warn!("currency fetch failed for '{league}': {err}");
                if let Some((mut rates, _)) = cached {
                    for rate in &mut rates {
                        rate.is_stale = true;
                    }
                    return Ok(rates);
                }
                Err(err)
            }
        }
    }

    pub async fn get_unique_rates(
        &self,
        league: &str,
        ttl_secs: u64,
        force_refresh: bool,
    ) -> Result<Vec<UniqueRate>, MarketError> {
        self.get_unique_rates_at(league, ttl_secs, force_refresh, now_unix_secs())
            .await
    }

    pub async fn get_unique_rates_at(
        &self,
        league: &str,
        ttl_secs: u64,
        force_refresh: bool,
        now_unix: u64,
    ) -> Result<Vec<UniqueRate>, MarketError> {
        let cache_key = format!("uniques:{}", league.trim().to_ascii_lowercase());
        let cached = self
            .cache
            .get::<Vec<UniqueRate>>(&cache_key, now_unix, ttl_secs)
            .ok()
            .flatten();

        if !force_refresh {
            if let Some((rates, false)) = cached.as_ref() {
                if !rates.is_empty() {
                    return Ok(rates.clone());
                }
            }
        }

        match self.provider.fetch_unique_rates(league).await {
            Ok(rates) if !rates.is_empty() => {
                if let Err(err) = self.cache.set(&cache_key, &rates, now_unix) {
                    tracing::warn!("failed to cache unique rates: {err}");
                }
                Ok(rates)
            }
            Ok(_) => {
                if let Some((mut rates, _)) = cached {
                    for rate in &mut rates {
                        rate.is_stale = true;
                    }
                    return Ok(rates);
                }
                Ok(Vec::new())
            }
            Err(err) => {
                tracing::warn!("unique fetch failed for '{league}': {err}");
                if let Some((mut rates, _)) = cached {
                    for rate in &mut rates {
                        rate.is_stale = true;
                    }
                    return Ok(rates);
                }
                Err(err)
            }
        }
    }
}
