use crate::item_parser::{ItemRarity, ParsedItem};
use crate::market_client::trade2::build_trade_url;
use crate::market_client::{CurrencyRate, UniqueRate};

use super::{CurrencyAmount, PriceCheckResult};

pub fn build_trade_site_url(league: &str, query_id: Option<&str>) -> String {
    build_trade_url(league, query_id)
}

fn round2(value: f64) -> f64 {
    (value * 100.0).round() / 100.0
}

fn to_display_amount(exalted_value: f64, divine_value: f64) -> CurrencyAmount {
    if divine_value >= 1.0 {
        CurrencyAmount {
            currency: "divine".to_string(),
            amount: round2(divine_value),
        }
    } else {
        CurrencyAmount {
            currency: "exalted".to_string(),
            amount: round2(exalted_value),
        }
    }
}

/// Provides cached instant pricing for currencies and uniques with zero Trade API calls.
pub fn lookup_instant_price_from_rates(
    league: &str,
    item: &ParsedItem,
    currency_rates: &[CurrencyRate],
    unique_rates: &[UniqueRate],
) -> Option<PriceCheckResult> {
    match item.rarity {
        ItemRarity::Currency => {
            let needle = item.base_type.trim().to_ascii_lowercase();
            let rate = currency_rates.iter().find(|r| {
                r.name.eq_ignore_ascii_case(&needle) || r.id.eq_ignore_ascii_case(&needle)
            })?;
            let display = to_display_amount(rate.exalted_value, rate.divine_value);

            Some(PriceCheckResult {
                source: "aggregator-cache".to_string(),
                league: Some(league.to_string()),
                query_id: None,
                trade_url: Some(build_trade_site_url(league, None)),
                total_listings: rate.liquidity.unwrap_or(0.0).round().max(0.0) as u32,
                median_price: Some(display.clone()),
                min_price: Some(display),
                p25_exalted: Some(round2(rate.exalted_value * 0.96)),
                p75_exalted: Some(round2(rate.exalted_value * 1.04)),
                listings: Vec::new(),
                histogram: Vec::new(),
                sparkline_7d: rate.sparkline_7d.clone(),
                change_7d_pct: Some(rate.change_7d_pct),
                liquidity: rate.liquidity,
                fetched_at: rate.updated_at.clone(),
                is_stale: rate.is_stale,
                rate_limit_note: None,
            })
        }
        ItemRarity::Unique => {
            let name_needle = item
                .name
                .as_deref()
                .unwrap_or(&item.base_type)
                .trim()
                .to_ascii_lowercase();
            let base_needle = item.base_type.trim().to_ascii_lowercase();
            let rate = unique_rates.iter().find(|r| {
                r.name.eq_ignore_ascii_case(&name_needle)
                    || r.name.eq_ignore_ascii_case(&base_needle)
                    || r.id.eq_ignore_ascii_case(&name_needle)
            })?;
            let display = to_display_amount(rate.exalted_value, rate.divine_value);

            Some(PriceCheckResult {
                source: "aggregator-cache".to_string(),
                league: Some(league.to_string()),
                query_id: None,
                trade_url: Some(build_trade_site_url(league, None)),
                total_listings: rate.liquidity.unwrap_or(0.0).round().max(0.0) as u32,
                median_price: Some(display.clone()),
                min_price: Some(display),
                p25_exalted: Some(round2(rate.exalted_value * 0.9)),
                p75_exalted: Some(round2(rate.exalted_value * 1.15)),
                listings: Vec::new(),
                histogram: Vec::new(),
                sparkline_7d: rate.sparkline_7d.clone(),
                change_7d_pct: Some(rate.change_7d_pct),
                liquidity: rate.liquidity,
                fetched_at: rate.updated_at.clone(),
                is_stale: rate.is_stale,
                rate_limit_note: None,
            })
        }
        _ => None,
    }
}

pub fn demo_fallback_unique_rates() -> Vec<UniqueRate> {
    vec![UniqueRate {
        id: "ghostwrithe".to_string(),
        name: "Ghostwrithe".to_string(),
        icon_url: None,
        category: "UniqueArmour".to_string(),
        exalted_value: 28.5,
        divine_value: 0.08,
        change_7d_pct: -2.4,
        sparkline_7d: vec![30.0, 29.5, 29.2, 28.8, 29.0, 28.6, 28.5],
        liquidity: Some(142.0),
        updated_at: "2026-12-27T09:00:00Z".to_string(),
        source: "demo-fallback".to_string(),
        is_stale: true,
    }]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::item_parser::parse_item;
    use crate::market_client::aggregator::demo_fallback_currency_rates;

    #[test]
    fn resolves_instant_price_for_currency_and_unique_only() {
        let currencies = demo_fallback_currency_rates();
        let uniques = demo_fallback_unique_rates();

        let divine =
            parse_item(include_str!("../../../fixtures/items/currency_divine.txt")).unwrap();
        let div_res = lookup_instant_price_from_rates("Standard", &divine, &currencies, &uniques)
            .expect("currency instant price");
        assert_eq!(div_res.source, "aggregator-cache");
        assert_eq!(div_res.median_price.unwrap().currency, "divine");
        assert!(div_res
            .trade_url
            .unwrap()
            .contains("/trade2/search/poe2/Standard"));

        let ghostwrithe =
            parse_item(include_str!("../../../fixtures/items/unique_body.txt")).unwrap();
        let uniq_res = lookup_instant_price_from_rates(
            "Conquerors of Wraeclast",
            &ghostwrithe,
            &currencies,
            &uniques,
        )
        .expect("unique instant price");
        assert_eq!(uniq_res.median_price.unwrap().amount, 28.5);
        assert!(uniq_res
            .trade_url
            .unwrap()
            .contains("Conquerors%20of%20Wraeclast"));

        let rare = parse_item(include_str!("../../../fixtures/items/rare_crossbow.txt")).unwrap();
        assert!(
            lookup_instant_price_from_rates("Standard", &rare, &currencies, &uniques).is_none()
        );
    }
}
