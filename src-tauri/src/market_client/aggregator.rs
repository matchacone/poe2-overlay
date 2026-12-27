use std::collections::HashMap;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use reqwest::{Client, Url};
use serde::Deserialize;

use super::{
    CurrencyRate, LeagueInfo, MarketDataProvider, MarketError, ProviderFuture, UniqueRate,
};

pub const USER_AGENT: &str = "poe2-overlay/0.1.0 (+https://github.com/matchacone/poe2-overlay)";
pub const DEFAULT_TRADE_LEAGUES_URL: &str = "https://www.pathofexile.com/api/trade2/data/leagues";
pub const DEFAULT_NINJA_BASE_URL: &str = "https://poe.ninja";
const REQUEST_TIMEOUT_SECS: u64 = 5;

const MAJOR_CURRENCY_ORDER: [&str; 8] = [
    "divine", "exalted", "chaos", "mirror", "annul", "regal", "alch", "vaal",
];

#[derive(Debug, Clone)]
pub struct HttpMarketProvider {
    client: Client,
    trade_leagues_url: String,
    ninja_base_url: String,
}

impl Default for HttpMarketProvider {
    fn default() -> Self {
        Self::new()
    }
}

impl HttpMarketProvider {
    pub fn new() -> Self {
        Self::with_endpoints(DEFAULT_TRADE_LEAGUES_URL, DEFAULT_NINJA_BASE_URL)
    }

    pub fn with_endpoints(trade_leagues_url: &str, ninja_base_url: &str) -> Self {
        let client = Client::builder()
            .user_agent(USER_AGENT)
            .timeout(Duration::from_secs(REQUEST_TIMEOUT_SECS))
            .build()
            .unwrap_or_else(|_| Client::new());

        Self {
            client,
            trade_leagues_url: trade_leagues_url.trim_end_matches('/').to_string(),
            ninja_base_url: ninja_base_url.trim_end_matches('/').to_string(),
        }
    }
}

#[derive(Debug, Deserialize)]
struct TradeLeaguesResponse {
    result: Vec<TradeLeagueEntry>,
}

#[derive(Debug, Deserialize)]
struct TradeLeagueEntry {
    id: String,
    #[serde(default)]
    realm: String,
    #[serde(default)]
    text: String,
}

#[derive(Debug, Deserialize)]
struct NinjaOverviewResponse {
    core: NinjaCore,
    #[serde(default)]
    items: Vec<NinjaItem>,
    #[serde(default)]
    lines: Vec<NinjaLine>,
}

#[derive(Debug, Deserialize)]
struct NinjaCore {
    #[serde(default)]
    items: Vec<NinjaItem>,
    #[serde(default)]
    rates: HashMap<String, f64>,
    #[serde(default)]
    primary: String,
}

#[derive(Debug, Clone, Deserialize)]
struct NinjaItem {
    id: String,
    name: String,
    #[serde(default)]
    image: Option<String>,
    #[serde(default)]
    category: Option<String>,
}

#[derive(Debug, Deserialize)]
struct NinjaLine {
    id: String,
    #[serde(rename = "primaryValue", default)]
    primary_value: f64,
    #[serde(rename = "volumePrimaryValue", default)]
    volume_primary_value: Option<f64>,
    #[serde(default)]
    sparkline: Option<NinjaSparkline>,
}

#[derive(Debug, Deserialize)]
struct NinjaSparkline {
    #[serde(rename = "totalChange", default)]
    total_change: f64,
    #[serde(default)]
    data: Vec<Option<f64>>,
}

fn round4(value: f64) -> f64 {
    (value * 10_000.0).round() / 10_000.0
}

fn round2(value: f64) -> f64 {
    (value * 100.0).round() / 100.0
}

pub fn format_unix_iso8601(unix_secs: u64) -> String {
    let days = (unix_secs / 86_400) as i64;
    let secs_of_day = unix_secs % 86_400;
    let hour = secs_of_day / 3_600;
    let minute = (secs_of_day % 3_600) / 60;
    let second = secs_of_day % 60;

    // Howard Hinnant's civil-from-days algorithm (UTC).
    let z = days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = (z - era * 146_097) as u64;
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let mut y = (yoe as i64) + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    if m <= 2 {
        y += 1;
    }

    format!("{y:04}-{m:02}-{d:02}T{hour:02}:{minute:02}:{second:02}Z")
}

fn current_iso_timestamp() -> String {
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    format_unix_iso8601(secs)
}

fn build_sparkline_prices(
    current_price: f64,
    sparkline: Option<&NinjaSparkline>,
) -> (f64, Vec<f64>) {
    let Some(spark) = sparkline else {
        return (0.0, vec![round4(current_price)]);
    };

    let change_pct = if spark.total_change.is_finite() {
        round2(spark.total_change)
    } else {
        0.0
    };

    let valid_deltas: Vec<f64> = spark
        .data
        .iter()
        .filter_map(|v| *v)
        .filter(|v| v.is_finite())
        .collect();

    if valid_deltas.is_empty() || !current_price.is_finite() || current_price <= 0.0 {
        return (change_pct, vec![round4(current_price.max(0.0))]);
    }

    let last_delta = *valid_deltas.last().unwrap_or(&change_pct);
    let end_factor = 1.0 + last_delta / 100.0;
    if end_factor <= 0.05 {
        return (change_pct, vec![round4(current_price); valid_deltas.len()]);
    }

    let base_price = current_price / end_factor;
    let series = valid_deltas
        .into_iter()
        .map(|delta| round4((base_price * (1.0 + delta / 100.0)).max(0.0)))
        .collect();

    (change_pct, series)
}

fn decode_currency_overview(resp: NinjaOverviewResponse, updated_at: &str) -> Vec<CurrencyRate> {
    let mut item_map: HashMap<String, NinjaItem> = HashMap::new();
    for item in resp.core.items.into_iter().chain(resp.items) {
        item_map.entry(item.id.clone()).or_insert(item);
    }

    let exalted_per_divine = resp
        .core
        .rates
        .get("exalted")
        .copied()
        .filter(|v| v.is_finite() && *v > 0.0)
        .or_else(|| {
            resp.lines
                .iter()
                .find(|l| l.id == "exalted")
                .map(|l| l.primary_value)
                .filter(|v| v.is_finite() && *v > 0.0)
                .map(|pv| 1.0 / pv)
        })
        .unwrap_or(1.0);

    let mut rates: Vec<CurrencyRate> = Vec::with_capacity(resp.lines.len() + 1);
    let mut seen_ids = std::collections::HashSet::new();
    let mut exalted_sparkline_ref: Option<(f64, Vec<f64>)> = None;

    for line in &resp.lines {
        if !line.primary_value.is_finite() || line.primary_value <= 0.0 {
            continue;
        }
        let item = item_map.get(&line.id);
        let name = item
            .map(|i| i.name.clone())
            .unwrap_or_else(|| line.id.clone());
        let category = item
            .and_then(|i| i.category.clone())
            .unwrap_or_else(|| "Currency".to_string());
        let icon_url = item.and_then(|i| i.image.clone());

        let divine_value = round4(line.primary_value);
        let exalted_value = round4(line.primary_value * exalted_per_divine);
        let (change_7d_pct, sparkline_7d) =
            build_sparkline_prices(exalted_value, line.sparkline.as_ref());

        if line.id == "exalted" {
            exalted_sparkline_ref = Some((change_7d_pct, sparkline_7d.clone()));
        }

        seen_ids.insert(line.id.clone());
        rates.push(CurrencyRate {
            id: line.id.clone(),
            name,
            icon_url,
            category,
            exalted_value,
            divine_value,
            change_7d_pct,
            sparkline_7d,
            liquidity: line.volume_primary_value.map(round2),
            updated_at: updated_at.to_string(),
            source: "poe.ninja".to_string(),
            is_stale: false,
        });
    }

    let primary_id = if resp.core.primary.is_empty() {
        "divine".to_string()
    } else {
        resp.core.primary
    };

    if !seen_ids.contains(&primary_id) {
        let primary_item = item_map.get(&primary_id);
        let (change_7d_pct, sparkline_7d) = if let Some((ex_chg, ex_series)) = exalted_sparkline_ref
        {
            let inverted: Vec<f64> = ex_series
                .iter()
                .filter(|v| **v > 0.0)
                .map(|v| round4((exalted_per_divine * exalted_per_divine) / *v))
                .collect();
            let pct = if let (Some(first), Some(last)) = (inverted.first(), inverted.last()) {
                if *first > 0.0 {
                    round2(((last - first) / first) * 100.0)
                } else {
                    round2(-ex_chg)
                }
            } else {
                round2(-ex_chg)
            };
            (pct, inverted)
        } else {
            (0.0, vec![round4(exalted_per_divine)])
        };

        rates.push(CurrencyRate {
            id: primary_id.clone(),
            name: primary_item
                .map(|i| i.name.clone())
                .unwrap_or_else(|| "Divine Orb".to_string()),
            icon_url: primary_item.and_then(|i| i.image.clone()),
            category: "Currency".to_string(),
            exalted_value: round4(exalted_per_divine),
            divine_value: 1.0,
            change_7d_pct,
            sparkline_7d,
            liquidity: None,
            updated_at: updated_at.to_string(),
            source: "poe.ninja".to_string(),
            is_stale: false,
        });
    }

    rates.sort_by(|a, b| {
        let rank_a = MAJOR_CURRENCY_ORDER
            .iter()
            .position(|id| *id == a.id)
            .unwrap_or(usize::MAX);
        let rank_b = MAJOR_CURRENCY_ORDER
            .iter()
            .position(|id| *id == b.id)
            .unwrap_or(usize::MAX);
        rank_a.cmp(&rank_b).then_with(|| {
            b.liquidity
                .unwrap_or(0.0)
                .partial_cmp(&a.liquidity.unwrap_or(0.0))
                .unwrap_or(std::cmp::Ordering::Equal)
        })
    });

    rates
}

fn decode_unique_overview(resp: NinjaOverviewResponse, updated_at: &str) -> Vec<UniqueRate> {
    let mut item_map: HashMap<String, NinjaItem> = HashMap::new();
    for item in resp.core.items.into_iter().chain(resp.items) {
        item_map.entry(item.id.clone()).or_insert(item);
    }

    let exalted_per_divine = resp
        .core
        .rates
        .get("exalted")
        .copied()
        .filter(|v| v.is_finite() && *v > 0.0)
        .unwrap_or(1.0);

    resp.lines
        .into_iter()
        .filter(|l| l.primary_value.is_finite() && l.primary_value > 0.0)
        .map(|line| {
            let item = item_map.get(&line.id);
            let divine_value = round4(line.primary_value);
            let exalted_value = round4(line.primary_value * exalted_per_divine);
            let (change_7d_pct, sparkline_7d) =
                build_sparkline_prices(exalted_value, line.sparkline.as_ref());

            UniqueRate {
                id: line.id.clone(),
                name: item
                    .map(|i| i.name.clone())
                    .unwrap_or_else(|| line.id.clone()),
                icon_url: item.and_then(|i| i.image.clone()),
                category: item
                    .and_then(|i| i.category.clone())
                    .unwrap_or_else(|| "Unique".to_string()),
                exalted_value,
                divine_value,
                change_7d_pct,
                sparkline_7d,
                liquidity: line.volume_primary_value.map(round2),
                updated_at: updated_at.to_string(),
                source: "poe.ninja".to_string(),
                is_stale: false,
            }
        })
        .collect()
}

impl MarketDataProvider for HttpMarketProvider {
    fn fetch_leagues(&self) -> ProviderFuture<'_, Vec<LeagueInfo>> {
        Box::pin(async move {
            let response = self
                .client
                .get(&self.trade_leagues_url)
                .send()
                .await
                .map_err(|err| MarketError::Network(err.to_string()))?;

            if !response.status().is_success() {
                return Err(MarketError::HttpStatus(response.status().as_u16()));
            }

            let decoded: TradeLeaguesResponse = response
                .json()
                .await
                .map_err(|err| MarketError::Decode(err.to_string()))?;

            let leagues = decoded
                .result
                .into_iter()
                .filter(|entry| entry.realm.is_empty() || entry.realm.eq_ignore_ascii_case("poe2"))
                .map(|entry| LeagueInfo {
                    id: entry.id.clone(),
                    text: if entry.text.is_empty() {
                        entry.id
                    } else {
                        entry.text
                    },
                    realm: if entry.realm.is_empty() {
                        "poe2".to_string()
                    } else {
                        entry.realm
                    },
                    is_stale: false,
                })
                .collect();

            Ok(leagues)
        })
    }

    fn fetch_currency_rates<'a>(
        &'a self,
        league: &'a str,
    ) -> ProviderFuture<'a, Vec<CurrencyRate>> {
        Box::pin(async move {
            let endpoint = format!(
                "{}/poe2/api/economy/exchange/current/overview",
                self.ninja_base_url
            );
            let url =
                Url::parse_with_params(&endpoint, &[("league", league), ("type", "Currency")])
                    .map_err(|err| MarketError::Network(err.to_string()))?;

            let response = self
                .client
                .get(url)
                .send()
                .await
                .map_err(|err| MarketError::Network(err.to_string()))?;

            if !response.status().is_success() {
                return Err(MarketError::HttpStatus(response.status().as_u16()));
            }

            let decoded: NinjaOverviewResponse = response
                .json()
                .await
                .map_err(|err| MarketError::Decode(err.to_string()))?;

            Ok(decode_currency_overview(decoded, &current_iso_timestamp()))
        })
    }

    fn fetch_unique_rates<'a>(&'a self, league: &'a str) -> ProviderFuture<'a, Vec<UniqueRate>> {
        Box::pin(async move {
            let endpoint = format!(
                "{}/poe2/api/economy/exchange/current/overview",
                self.ninja_base_url
            );
            let url =
                Url::parse_with_params(&endpoint, &[("league", league), ("type", "UniqueArmour")])
                    .map_err(|err| MarketError::Network(err.to_string()))?;

            let response = self
                .client
                .get(url)
                .send()
                .await
                .map_err(|err| MarketError::Network(err.to_string()))?;

            if !response.status().is_success() {
                return Err(MarketError::HttpStatus(response.status().as_u16()));
            }

            let decoded: NinjaOverviewResponse = response
                .json()
                .await
                .map_err(|err| MarketError::Decode(err.to_string()))?;

            Ok(decode_unique_overview(decoded, &current_iso_timestamp()))
        })
    }
}

pub fn offline_fallback_leagues() -> Vec<LeagueInfo> {
    vec![
        LeagueInfo {
            id: "Standard".to_string(),
            text: "Standard".to_string(),
            realm: "poe2".to_string(),
            is_stale: true,
        },
        LeagueInfo {
            id: "Hardcore".to_string(),
            text: "Hardcore".to_string(),
            realm: "poe2".to_string(),
            is_stale: true,
        },
    ]
}

pub fn demo_fallback_currency_rates() -> Vec<CurrencyRate> {
    let updated_at = current_iso_timestamp();
    vec![
        CurrencyRate {
            id: "divine".to_string(),
            name: "Divine Orb".to_string(),
            icon_url: None,
            category: "Currency".to_string(),
            exalted_value: 356.7,
            divine_value: 1.0,
            change_7d_pct: 4.2,
            sparkline_7d: vec![342.0, 345.5, 349.0, 347.2, 352.1, 354.0, 356.7],
            liquidity: Some(12837.0),
            updated_at: updated_at.clone(),
            source: "demo-fallback".to_string(),
            is_stale: true,
        },
        CurrencyRate {
            id: "exalted".to_string(),
            name: "Exalted Orb".to_string(),
            icon_url: None,
            category: "Currency".to_string(),
            exalted_value: 1.0,
            divine_value: round4(1.0 / 356.7),
            change_7d_pct: -2.1,
            sparkline_7d: vec![1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0],
            liquidity: Some(25400.0),
            updated_at: updated_at.clone(),
            source: "demo-fallback".to_string(),
            is_stale: true,
        },
        CurrencyRate {
            id: "chaos".to_string(),
            name: "Chaos Orb".to_string(),
            icon_url: None,
            category: "Currency".to_string(),
            exalted_value: 14.76,
            divine_value: round4(1.0 / 24.17),
            change_7d_pct: 1.8,
            sparkline_7d: vec![14.2, 14.3, 14.5, 14.4, 14.6, 14.7, 14.76],
            liquidity: Some(6420.0),
            updated_at: updated_at.clone(),
            source: "demo-fallback".to_string(),
            is_stale: true,
        },
        CurrencyRate {
            id: "annul".to_string(),
            name: "Orb of Annulment".to_string(),
            icon_url: None,
            category: "Currency".to_string(),
            exalted_value: 12.4,
            divine_value: round4(12.4 / 356.7),
            change_7d_pct: -3.5,
            sparkline_7d: vec![13.1, 12.9, 12.8, 12.6, 12.7, 12.5, 12.4],
            liquidity: Some(980.0),
            updated_at: updated_at.clone(),
            source: "demo-fallback".to_string(),
            is_stale: true,
        },
        CurrencyRate {
            id: "alch".to_string(),
            name: "Orb of Alchemy".to_string(),
            icon_url: None,
            category: "Currency".to_string(),
            exalted_value: 1.27,
            divine_value: round4(1.27 / 356.7),
            change_7d_pct: -0.9,
            sparkline_7d: vec![1.31, 1.3, 1.28, 1.29, 1.28, 1.27, 1.27],
            liquidity: Some(1540.0),
            updated_at: updated_at.clone(),
            source: "demo-fallback".to_string(),
            is_stale: true,
        },
        CurrencyRate {
            id: "regal".to_string(),
            name: "Regal Orb".to_string(),
            icon_url: None,
            category: "Currency".to_string(),
            exalted_value: 0.48,
            divine_value: round4(0.48 / 356.7),
            change_7d_pct: 0.6,
            sparkline_7d: vec![0.46, 0.47, 0.47, 0.48, 0.48, 0.47, 0.48],
            liquidity: Some(1120.0),
            updated_at,
            source: "demo-fallback".to_string(),
            is_stale: true,
        },
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_unix_timestamp_to_iso8601_utc() {
        assert_eq!(format_unix_iso8601(0), "1970-01-01T00:00:00Z");
        assert_eq!(format_unix_iso8601(1_735_689_600), "2025-01-01T00:00:00Z");
    }

    #[test]
    fn decodes_poe_ninja_currency_overview_and_synthesizes_divine() {
        let json = r#"{
            "core": {
                "items": [
                    { "id": "divine", "name": "Divine Orb", "image": "https://img/div.webp", "category": "Currency" },
                    { "id": "exalted", "name": "Exalted Orb", "image": "https://img/ex.webp", "category": "Currency" }
                ],
                "rates": { "exalted": 356.7, "chaos": 24.17 },
                "primary": "divine"
            },
            "items": [
                { "id": "exalted", "name": "Exalted Orb", "category": "Currency" },
                { "id": "alch", "name": "Orb of Alchemy", "category": "Currency" }
            ],
            "lines": [
                {
                    "id": "exalted",
                    "primaryValue": 0.002803,
                    "volumePrimaryValue": 12837.0,
                    "sparkline": { "totalChange": -13.3, "data": [-0.84, 2.99, null, -11.46, -13.3] }
                },
                {
                    "id": "alch",
                    "primaryValue": 0.003573,
                    "volumePrimaryValue": 367.7,
                    "sparkline": { "totalChange": -12.64, "data": [-6.33, 7.19, -12.64] }
                }
            ]
        }"#;

        let decoded: NinjaOverviewResponse = serde_json::from_str(json).expect("decode ninja");
        let rates = decode_currency_overview(decoded, "2026-12-27T09:00:00Z");

        assert_eq!(rates[0].id, "divine");
        assert!((rates[0].exalted_value - 356.7).abs() < 0.01);
        assert_eq!(rates[0].divine_value, 1.0);
        assert!(!rates[0].is_stale);

        let ex = rates.iter().find(|r| r.id == "exalted").expect("exalted");
        assert!((ex.exalted_value - 1.0).abs() < 0.01);
        assert_eq!(ex.sparkline_7d.len(), 4);

        let alch = rates.iter().find(|r| r.id == "alch").expect("alch");
        assert_eq!(alch.name, "Orb of Alchemy");
        assert!(alch.exalted_value > 1.0);
    }
}
