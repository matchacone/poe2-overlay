use std::collections::HashMap;

use serde_json::{json, Value};

use crate::item_parser::{ModKind, ParsedItem};

use super::PriceFilterSelection;

const HIGH_SIGNAL_FAMILIES: [&str; 9] = [
    "Life",
    "FireResistance",
    "ColdResistance",
    "LightningResistance",
    "ChaosResistance",
    "PhysicalDamage",
    "AttackSpeed",
    "MovementSpeed",
    "Spirit",
];

fn lookup_stat_id(template: &str, stat_map: &HashMap<String, String>) -> Option<String> {
    let lower = template.trim().to_ascii_lowercase();
    if let Some(id) = stat_map.get(&lower) {
        return Some(id.clone());
    }
    if let Some(without_plus) = lower.strip_prefix('+') {
        if let Some(id) = stat_map.get(without_plus) {
            return Some(id.clone());
        }
    } else {
        let with_plus = format!("+{lower}");
        if let Some(id) = stat_map.get(&with_plus) {
            return Some(id.clone());
        }
    }
    None
}

fn suggested_min(value: f64) -> Option<f64> {
    if !value.is_finite() || value <= 0.0 {
        return None;
    }
    Some((value * 0.85).floor().max(1.0))
}

pub fn build_default_filters(
    item: &ParsedItem,
    stat_map: &HashMap<String, String>,
) -> Vec<PriceFilterSelection> {
    let mut filters: Vec<PriceFilterSelection> = Vec::new();

    if let Some(ilvl) = item.item_level {
        if ilvl >= 75 {
            filters.push(PriceFilterSelection {
                stat_id: Some("ilvl".to_string()),
                label: format!("Item Level ≥ {ilvl}"),
                enabled: false,
                min: Some(ilvl as f64),
                max: None,
                kind: "property".to_string(),
            });
        }
    }

    if item.sockets > 0 {
        filters.push(PriceFilterSelection {
            stat_id: Some("sockets".to_string()),
            label: format!("Sockets ({})", item.sockets),
            enabled: false,
            min: Some(item.sockets as f64),
            max: None,
            kind: "property".to_string(),
        });
    }

    if let Some(weapon) = &item.weapon_stats {
        filters.push(PriceFilterSelection {
            stat_id: Some("dps".to_string()),
            label: format!("Total DPS ({:.1})", weapon.total_dps),
            enabled: weapon.total_dps > 0.0,
            min: suggested_min(weapon.total_dps),
            max: None,
            kind: "property".to_string(),
        });
    }

    if let Some(def) = &item.defense_stats {
        if let Some(es) = def.energy_shield {
            filters.push(PriceFilterSelection {
                stat_id: Some("es".to_string()),
                label: format!("Energy Shield ({es})"),
                enabled: false,
                min: suggested_min(es as f64),
                max: None,
                kind: "property".to_string(),
            });
        }
        if let Some(armour) = def.armour {
            filters.push(PriceFilterSelection {
                stat_id: Some("ar".to_string()),
                label: format!("Armour ({armour})"),
                enabled: false,
                min: suggested_min(armour as f64),
                max: None,
                kind: "property".to_string(),
            });
        }
        if let Some(ev) = def.evasion {
            filters.push(PriceFilterSelection {
                stat_id: Some("ev".to_string()),
                label: format!("Evasion ({ev})"),
                enabled: false,
                min: suggested_min(ev as f64),
                max: None,
                kind: "property".to_string(),
            });
        }
    }

    let mut auto_enabled_mods = 0usize;
    for m in &item.mods {
        if !matches!(
            m.kind,
            ModKind::Explicit | ModKind::Implicit | ModKind::Desecrated
        ) {
            continue;
        }
        let stat_id = lookup_stat_id(&m.normalized_template, stat_map);
        let min_val = m.values.first().copied().and_then(suggested_min);
        let is_high_signal = m
            .mod_family
            .as_deref()
            .is_some_and(|fam| HIGH_SIGNAL_FAMILIES.contains(&fam));
        let should_enable = is_high_signal
            && auto_enabled_mods < 3
            && matches!(m.kind, ModKind::Explicit | ModKind::Desecrated);
        if should_enable {
            auto_enabled_mods += 1;
        }

        let kind = match m.kind {
            ModKind::Implicit => "implicit",
            _ => "explicit",
        };

        filters.push(PriceFilterSelection {
            stat_id,
            label: m.normalized_template.clone(),
            enabled: should_enable,
            min: min_val,
            max: None,
            kind: kind.to_string(),
        });
    }

    filters
}

fn map_item_category(item_class: &str) -> Option<&'static str> {
    let lower = item_class.to_ascii_lowercase();
    if lower.contains("crossbow") {
        Some("weapon.crossbow")
    } else if lower.contains("bow") {
        Some("weapon.bow")
    } else if lower.contains("ring") {
        Some("accessory.ring")
    } else if lower.contains("amulet") {
        Some("accessory.amulet")
    } else if lower.contains("belt") {
        Some("accessory.belt")
    } else if lower.contains("body armour") {
        Some("armour.chest")
    } else if lower.contains("helmet") {
        Some("armour.helmet")
    } else if lower.contains("gloves") {
        Some("armour.gloves")
    } else if lower.contains("boots") {
        Some("armour.boots")
    } else if lower.contains("shield") {
        Some("armour.shield")
    } else if lower.contains("wand") {
        Some("weapon.wand")
    } else if lower.contains("staff") {
        Some("weapon.staff")
    } else if lower.contains("waystone") {
        Some("map.waystone")
    } else {
        None
    }
}

pub fn build_trade_query_payload(item: &ParsedItem, filters: &[PriceFilterSelection]) -> Value {
    let mut stat_filters: Vec<Value> = Vec::new();
    let mut misc_filters = serde_json::Map::new();
    let mut equip_filters = serde_json::Map::new();

    for f in filters {
        if !f.enabled {
            continue;
        }
        let Some(ref id) = f.stat_id else {
            continue;
        };

        if f.kind == "property" {
            let mut bounds = serde_json::Map::new();
            if let Some(min) = f.min {
                bounds.insert("min".to_string(), json!(min));
            }
            if let Some(max) = f.max {
                bounds.insert("max".to_string(), json!(max));
            }
            if bounds.is_empty() {
                continue;
            }
            match id.as_str() {
                "ilvl" => {
                    misc_filters.insert("ilvl".to_string(), Value::Object(bounds));
                }
                "sockets" => {
                    equip_filters.insert("rune_sockets".to_string(), Value::Object(bounds));
                }
                "dps" | "es" | "ar" | "ev" => {
                    equip_filters.insert(id.clone(), Value::Object(bounds));
                }
                _ => {}
            }
        } else {
            let mut value_obj = serde_json::Map::new();
            if let Some(min) = f.min {
                value_obj.insert("min".to_string(), json!(min));
            }
            if let Some(max) = f.max {
                value_obj.insert("max".to_string(), json!(max));
            }
            stat_filters.push(json!({
                "id": id,
                "value": Value::Object(value_obj),
                "disabled": false,
            }));
        }
    }

    let mut query_filters = serde_json::Map::new();
    if let Some(cat) = map_item_category(&item.item_class) {
        query_filters.insert(
            "type_filters".to_string(),
            json!({ "filters": { "category": { "option": cat } } }),
        );
    }
    if !misc_filters.is_empty() {
        query_filters.insert(
            "misc_filters".to_string(),
            json!({ "filters": Value::Object(misc_filters) }),
        );
    }
    if !equip_filters.is_empty() {
        query_filters.insert(
            "equipment_filters".to_string(),
            json!({ "filters": Value::Object(equip_filters) }),
        );
    }

    let mut query = serde_json::Map::new();
    query.insert("status".to_string(), json!({ "option": "online" }));
    query.insert(
        "stats".to_string(),
        json!([{ "type": "and", "filters": stat_filters }]),
    );
    query.insert("filters".to_string(), Value::Object(query_filters));

    json!({
        "query": Value::Object(query),
        "sort": { "price": "asc" }
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::item_parser::parse_item;

    #[test]
    fn builds_default_filters_with_min_values_and_resolves_stat_ids() {
        let ring = parse_item(include_str!(
            "../../../fixtures/items/rare_ring_advanced.txt"
        ))
        .unwrap();
        let mut stat_map = HashMap::new();
        stat_map.insert(
            "+# to maximum life".to_string(),
            "explicit.stat_3299347043".to_string(),
        );
        stat_map.insert(
            "+#% to fire resistance".to_string(),
            "explicit.stat_3372524247".to_string(),
        );

        let filters = build_default_filters(&ring, &stat_map);
        let life = filters
            .iter()
            .find(|f| f.label == "+# to maximum Life")
            .expect("life filter");
        assert!(life.enabled);
        assert_eq!(life.stat_id.as_deref(), Some("explicit.stat_3299347043"));
        assert_eq!(life.min, Some(78.0));

        let payload = build_trade_query_payload(&ring, &filters);
        assert_eq!(payload["sort"]["price"], "asc");
        assert_eq!(
            payload["query"]["filters"]["type_filters"]["filters"]["category"]["option"],
            "accessory.ring"
        );
        let stat_arr = payload["query"]["stats"][0]["filters"].as_array().unwrap();
        assert!(!stat_arr.is_empty());
    }

    #[test]
    fn enables_weapon_dps_filter_on_rare_crossbow() {
        let xbow = parse_item(include_str!("../../../fixtures/items/rare_crossbow.txt")).unwrap();
        let filters = build_default_filters(&xbow, &HashMap::new());
        let dps = filters
            .iter()
            .find(|f| f.stat_id.as_deref() == Some("dps"))
            .expect("dps filter");
        assert!(dps.enabled);
        assert_eq!(dps.min, Some(300.0));
    }
}
