use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use crate::error::AppError;
use crate::market_client::CurrencyRate;

const CURRENCY_TOOLTIPS_JSON: &str = include_str!("../../../data/currency-tooltips.json");

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct CurrencyTooltip {
    pub id: String,
    pub name: String,
    pub short_summary: String,
    pub crafting_tip: String,
    pub tier: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ConversionResult {
    pub from_id: String,
    pub to_id: String,
    pub amount: f64,
    pub converted_amount: f64,
    pub unit_rate: f64,
    pub inverse_rate: f64,
    pub exalted_value: f64,
    pub divine_value: f64,
    pub is_stale: bool,
    pub updated_at: String,
}

pub fn load_currency_tooltips() -> HashMap<String, CurrencyTooltip> {
    serde_json::from_str(CURRENCY_TOOLTIPS_JSON).unwrap_or_default()
}

fn find_rate<'a>(rates: &'a [CurrencyRate], query: &str) -> Option<&'a CurrencyRate> {
    let needle = query.trim().to_ascii_lowercase();
    rates
        .iter()
        .find(|r| r.id.eq_ignore_ascii_case(&needle) || r.name.eq_ignore_ascii_case(&needle))
}

fn round4(value: f64) -> f64 {
    (value * 10_000.0).round() / 10_000.0
}

pub fn convert_currency_with_rates(
    rates: &[CurrencyRate],
    from: &str,
    to: &str,
    amount: f64,
) -> Result<ConversionResult, AppError> {
    if !amount.is_finite() || amount < 0.0 {
        return Err(AppError::Config(
            "conversion amount must be a non-negative finite number".to_string(),
        ));
    }

    let from_rate = find_rate(rates, from)
        .ok_or_else(|| AppError::Config(format!("unknown source currency '{from}'")))?;
    let to_rate = find_rate(rates, to)
        .ok_or_else(|| AppError::Config(format!("unknown target currency '{to}'")))?;

    if from_rate.exalted_value <= 0.0 || to_rate.exalted_value <= 0.0 {
        return Err(AppError::Config(
            "cannot convert currencies with non-positive rates".to_string(),
        ));
    }

    let unit_rate = from_rate.exalted_value / to_rate.exalted_value;
    let inverse_rate = to_rate.exalted_value / from_rate.exalted_value;
    let converted_amount = amount * unit_rate;
    let exalted_value = amount * from_rate.exalted_value;
    let divine_value = amount * from_rate.divine_value;

    Ok(ConversionResult {
        from_id: from_rate.id.clone(),
        to_id: to_rate.id.clone(),
        amount,
        converted_amount: round4(converted_amount),
        unit_rate: round4(unit_rate),
        inverse_rate: round4(inverse_rate),
        exalted_value: round4(exalted_value),
        divine_value: round4(divine_value),
        is_stale: from_rate.is_stale || to_rate.is_stale,
        updated_at: from_rate.updated_at.clone(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::market_client::aggregator::demo_fallback_currency_rates;

    #[test]
    fn converts_bidirectionally_and_handles_zero_amount() {
        let rates = demo_fallback_currency_rates();

        let div_to_ex = convert_currency_with_rates(&rates, "divine", "exalted", 2.0)
            .expect("divine to exalted");
        assert!((div_to_ex.converted_amount - 713.4).abs() < 0.1);
        assert!((div_to_ex.unit_rate - 356.7).abs() < 0.1);
        assert!(div_to_ex.is_stale);

        let ex_to_div = convert_currency_with_rates(&rates, "exalted", "divine", 356.7)
            .expect("exalted to divine");
        assert!((ex_to_div.converted_amount - 1.0).abs() < 0.01);

        let zero = convert_currency_with_rates(&rates, "divine", "exalted", 0.0)
            .expect("zero amount valid");
        assert_eq!(zero.converted_amount, 0.0);
        assert_eq!(zero.exalted_value, 0.0);
    }

    #[test]
    fn rejects_negative_or_unknown_currencies() {
        let rates = demo_fallback_currency_rates();
        assert!(convert_currency_with_rates(&rates, "divine", "exalted", -1.0).is_err());
        assert!(convert_currency_with_rates(&rates, "mirror", "exalted", 1.0).is_err());
    }

    #[test]
    fn loads_bundled_currency_tooltips() {
        let tooltips = load_currency_tooltips();
        assert!(tooltips.len() >= 15);
        assert!(tooltips.contains_key("divine"));
        assert!(tooltips.contains_key("exalted"));
        assert!(tooltips.contains_key("chaos"));
        assert!(tooltips.contains_key("annul"));
    }
}
