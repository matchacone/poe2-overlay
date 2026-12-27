use crate::market_client::trade2::TradeListingRaw;
use crate::market_client::CurrencyRate;

use super::{CurrencyAmount, PriceHistogramBucket, PriceListing};

fn round2(value: f64) -> f64 {
    (value * 100.0).round() / 100.0
}

fn normalize_currency_id(raw: &str) -> &str {
    match raw.trim().to_ascii_lowercase().as_str() {
        "exalted" | "exalted orb" | "ex" => "exalted",
        "divine" | "divine orb" | "div" => "divine",
        "chaos" | "chaos orb" => "chaos",
        "alch" | "alchemy" => "alch",
        "regal" => "regal",
        "annul" | "annulment" => "annul",
        _ => raw,
    }
}

pub fn convert_to_exalted(price: &CurrencyAmount, rates: &[CurrencyRate]) -> f64 {
    let key = normalize_currency_id(&price.currency);
    if key == "exalted" {
        return price.amount;
    }
    if let Some(rate) = rates
        .iter()
        .find(|r| r.id.eq_ignore_ascii_case(key) || r.name.eq_ignore_ascii_case(&price.currency))
    {
        return price.amount * rate.exalted_value;
    }
    price.amount
}

fn percentile(sorted: &[f64], p: f64) -> Option<f64> {
    if sorted.is_empty() {
        return None;
    }
    if sorted.len() == 1 {
        return Some(sorted[0]);
    }
    let idx = p.clamp(0.0, 1.0) * (sorted.len() - 1) as f64;
    let lo = idx.floor() as usize;
    let hi = idx.ceil() as usize;
    if lo == hi {
        Some(sorted[lo])
    } else {
        let frac = idx - lo as f64;
        Some(sorted[lo] + (sorted[hi] - sorted[lo]) * frac)
    }
}

/// Applies IQR outlier trimming when sample size >= 6; never returns empty for non-empty input.
pub fn trim_outliers(sorted_values: &[f64]) -> Vec<f64> {
    if sorted_values.len() < 6 {
        return sorted_values.to_vec();
    }
    let q1 = percentile(sorted_values, 0.25).unwrap_or(sorted_values[0]);
    let q3 = percentile(sorted_values, 0.75).unwrap_or(*sorted_values.last().unwrap());
    let iqr = (q3 - q1).max(0.0);
    let lower = (q1 - 1.5 * iqr).max(0.0);
    let upper = q3 + 1.5 * iqr;

    let trimmed: Vec<f64> = sorted_values
        .iter()
        .copied()
        .filter(|&v| v >= lower && v <= upper)
        .collect();

    if trimmed.is_empty() {
        sorted_values.to_vec()
    } else {
        trimmed
    }
}

pub fn build_histogram(values: &[f64], max_buckets: usize) -> Vec<PriceHistogramBucket> {
    if values.is_empty() || max_buckets == 0 {
        return Vec::new();
    }
    let min = values.iter().copied().fold(f64::INFINITY, f64::min);
    let max = values.iter().copied().fold(f64::NEG_INFINITY, f64::max);

    if (max - min).abs() < 1e-6 {
        return vec![PriceHistogramBucket {
            label: format!("{min:.0} Ex"),
            min_exalted: round2(min),
            max_exalted: round2(max),
            count: values.len() as u32,
        }];
    }

    let bucket_count = max_buckets.min(values.len()).max(1);
    let step = (max - min) / bucket_count as f64;
    let mut counts = vec![0u32; bucket_count];

    for &val in values {
        let idx = ((val - min) / step).floor() as usize;
        let clamped = idx.min(bucket_count - 1);
        counts[clamped] += 1;
    }

    counts
        .into_iter()
        .enumerate()
        .map(|(i, count)| {
            let b_min = min + step * i as f64;
            let b_max = if i + 1 == bucket_count {
                max
            } else {
                min + step * (i + 1) as f64
            };
            PriceHistogramBucket {
                label: format!("{b_min:.0}–{b_max:.0}"),
                min_exalted: round2(b_min),
                max_exalted: round2(b_max),
                count,
            }
        })
        .collect()
}

#[allow(clippy::type_complexity)]
pub fn summarize_listings(
    raw_listings: Vec<TradeListingRaw>,
    rates: &[CurrencyRate],
) -> (
    Vec<PriceListing>,
    Option<CurrencyAmount>,
    Option<CurrencyAmount>,
    Option<f64>,
    Option<f64>,
    Vec<PriceHistogramBucket>,
) {
    let mut listings: Vec<PriceListing> = raw_listings
        .into_iter()
        .map(|raw| {
            let price = CurrencyAmount {
                currency: raw.currency,
                amount: round2(raw.amount),
            };
            let exalted_equivalent = round2(convert_to_exalted(&price, rates));
            PriceListing {
                price,
                exalted_equivalent,
                indexed_at: raw.indexed_at,
                account_name: raw.account_name,
                whisper_available: raw.whisper_available,
            }
        })
        .collect();

    listings.sort_by(|a, b| {
        a.exalted_equivalent
            .partial_cmp(&b.exalted_equivalent)
            .unwrap_or(std::cmp::Ordering::Equal)
    });

    let mut ex_values: Vec<f64> = listings.iter().map(|l| l.exalted_equivalent).collect();
    ex_values.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));

    let trimmed = trim_outliers(&ex_values);
    let median_ex = percentile(&trimmed, 0.5).map(round2);
    let p25 = percentile(&trimmed, 0.25).map(round2);
    let p75 = percentile(&trimmed, 0.75).map(round2);
    let min_price = listings.first().map(|l| l.price.clone());
    let median_price = median_ex.map(|amount| CurrencyAmount {
        currency: "exalted".to_string(),
        amount,
    });
    let histogram = build_histogram(&trimmed, 6);

    (listings, median_price, min_price, p25, p75, histogram)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn trims_extreme_outliers_and_buckets_histogram() {
        let sorted = vec![10.0, 12.0, 13.0, 14.0, 15.0, 16.0, 500.0];
        let trimmed = trim_outliers(&sorted);
        assert!(!trimmed.contains(&500.0));
        assert_eq!(trimmed.len(), 6);

        let buckets = build_histogram(&trimmed, 3);
        assert_eq!(buckets.len(), 3);
        let total: u32 = buckets.iter().map(|b| b.count).sum();
        assert_eq!(total, 6);
    }

    #[test]
    fn summarizes_listings_with_median_and_percentiles() {
        let raw = vec![
            TradeListingRaw {
                amount: 10.0,
                currency: "exalted".to_string(),
                indexed_at: "t".to_string(),
                account_name: "A".to_string(),
                whisper_available: true,
            },
            TradeListingRaw {
                amount: 20.0,
                currency: "exalted".to_string(),
                indexed_at: "t".to_string(),
                account_name: "B".to_string(),
                whisper_available: true,
            },
            TradeListingRaw {
                amount: 30.0,
                currency: "exalted".to_string(),
                indexed_at: "t".to_string(),
                account_name: "C".to_string(),
                whisper_available: true,
            },
        ];

        let (listings, median, min, p25, p75, hist) = summarize_listings(raw, &[]);
        assert_eq!(listings.len(), 3);
        assert_eq!(median.unwrap().amount, 20.0);
        assert_eq!(min.unwrap().amount, 10.0);
        assert_eq!(p25, Some(15.0));
        assert_eq!(p75, Some(25.0));
        assert!(!hist.is_empty());
    }
}
