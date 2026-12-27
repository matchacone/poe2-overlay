pub mod filters;
pub mod instant;
pub mod stats;

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct CurrencyAmount {
    pub currency: String,
    pub amount: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct PriceFilterSelection {
    pub stat_id: Option<String>,
    pub label: String,
    pub enabled: bool,
    pub min: Option<f64>,
    pub max: Option<f64>,
    pub kind: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct PriceListing {
    pub price: CurrencyAmount,
    pub exalted_equivalent: f64,
    pub indexed_at: String,
    pub account_name: String,
    pub whisper_available: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct PriceHistogramBucket {
    pub label: String,
    pub min_exalted: f64,
    pub max_exalted: f64,
    pub count: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct PriceCheckResult {
    pub source: String,
    pub league: Option<String>,
    pub query_id: Option<String>,
    pub trade_url: Option<String>,
    pub total_listings: u32,
    pub median_price: Option<CurrencyAmount>,
    pub min_price: Option<CurrencyAmount>,
    pub p25_exalted: Option<f64>,
    pub p75_exalted: Option<f64>,
    pub listings: Vec<PriceListing>,
    pub histogram: Vec<PriceHistogramBucket>,
    pub sparkline_7d: Vec<f64>,
    pub change_7d_pct: Option<f64>,
    pub liquidity: Option<f64>,
    pub fetched_at: String,
    pub is_stale: bool,
    pub rate_limit_note: Option<String>,
}
