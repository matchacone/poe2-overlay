use std::collections::{BTreeSet, HashMap};

use crate::item_parser::{AffixSlotSummary, ModKind, ParsedItem};

use super::{AffixComparison, EquipmentSlot, GearDiffResult, StatDelta, StatWeightProfile};

const SIDEGRADE_THRESHOLD: f64 = 5.0;

fn round2(value: f64) -> f64 {
    (value * 100.0).round() / 100.0
}

fn stat_label(key: &str) -> String {
    match key {
        "weapon_total_dps" => "Weapon Total DPS".to_string(),
        "weapon_phys_dps" => "Physical DPS".to_string(),
        "weapon_ele_dps" => "Elemental DPS".to_string(),
        "max_life" => "Maximum Life".to_string(),
        "max_mana" => "Maximum Mana".to_string(),
        "fire_res" => "Fire Resistance".to_string(),
        "cold_res" => "Cold Resistance".to_string(),
        "lightning_res" => "Lightning Resistance".to_string(),
        "chaos_res" => "Chaos Resistance".to_string(),
        "movement_speed" => "Movement Speed".to_string(),
        "attack_speed" => "Attack Speed".to_string(),
        "crit_damage" => "Critical Damage Bonus".to_string(),
        "energy_shield" => "Energy Shield".to_string(),
        "armour" => "Armour".to_string(),
        "evasion" => "Evasion".to_string(),
        "block_chance" => "Block Chance".to_string(),
        "spirit" => "Spirit".to_string(),
        "strength" => "Strength".to_string(),
        "dexterity" => "Dexterity".to_string(),
        "intelligence" => "Intelligence".to_string(),
        "item_rarity" => "Item Rarity".to_string(),
        "open_prefixes" => "Open Prefixes".to_string(),
        "open_suffixes" => "Open Suffixes".to_string(),
        other => other.replace('_', " "),
    }
}

fn add_stat(stats: &mut HashMap<String, f64>, key: &str, value: f64) {
    if value.is_finite() && value != 0.0 {
        *stats.entry(key.to_string()).or_insert(0.0) += value;
    }
}

/// Extracts comparable normalized numeric stats from a parsed PoE 2 item.
pub fn extract_item_stats(item: &ParsedItem) -> HashMap<String, f64> {
    let mut stats = HashMap::new();

    if let Some(weapon) = &item.weapon_stats {
        add_stat(&mut stats, "weapon_total_dps", weapon.total_dps);
        add_stat(&mut stats, "weapon_phys_dps", weapon.physical_dps);
        add_stat(&mut stats, "weapon_ele_dps", weapon.elemental_dps);
    }

    if let Some(def) = &item.defense_stats {
        if let Some(ar) = def.armour {
            add_stat(&mut stats, "armour", ar as f64);
        }
        if let Some(ev) = def.evasion {
            add_stat(&mut stats, "evasion", ev as f64);
        }
        if let Some(es) = def.energy_shield {
            add_stat(&mut stats, "energy_shield", es as f64);
        }
        if let Some(block) = def.block_chance {
            add_stat(&mut stats, "block_chance", block as f64);
        }
        if let Some(spirit) = def.spirit {
            add_stat(&mut stats, "spirit", spirit as f64);
        }
    }

    for m in &item.mods {
        if !matches!(
            m.kind,
            ModKind::Explicit
                | ModKind::Implicit
                | ModKind::Desecrated
                | ModKind::Rune
                | ModKind::Enchant
        ) {
            continue;
        }
        let Some(&val) = m.values.first() else {
            continue;
        };
        let lower = m.normalized_template.to_ascii_lowercase();

        if lower.contains("all elemental resistances") {
            add_stat(&mut stats, "fire_res", val);
            add_stat(&mut stats, "cold_res", val);
            add_stat(&mut stats, "lightning_res", val);
        } else if lower.contains("fire resistance") {
            add_stat(&mut stats, "fire_res", val);
        } else if lower.contains("cold resistance") {
            add_stat(&mut stats, "cold_res", val);
        } else if lower.contains("lightning resistance") {
            add_stat(&mut stats, "lightning_res", val);
        } else if lower.contains("chaos resistance") {
            add_stat(&mut stats, "chaos_res", val);
        } else if lower.contains("maximum life") {
            add_stat(&mut stats, "max_life", val);
        } else if lower.contains("maximum mana") {
            add_stat(&mut stats, "max_mana", val);
        } else if lower.contains("movement speed") {
            add_stat(&mut stats, "movement_speed", val);
        } else if lower.contains("attack speed") {
            add_stat(&mut stats, "attack_speed", val);
        } else if lower.contains("critical damage") {
            add_stat(&mut stats, "crit_damage", val);
        } else if lower.contains("to all attributes") {
            add_stat(&mut stats, "strength", val);
            add_stat(&mut stats, "dexterity", val);
            add_stat(&mut stats, "intelligence", val);
        } else if lower.contains("to strength") {
            add_stat(&mut stats, "strength", val);
        } else if lower.contains("to dexterity") {
            add_stat(&mut stats, "dexterity", val);
        } else if lower.contains("to intelligence") {
            add_stat(&mut stats, "intelligence", val);
        } else if lower.contains("to spirit") {
            add_stat(&mut stats, "spirit", val);
        } else if lower.contains("rarity of items") {
            add_stat(&mut stats, "item_rarity", val);
        } else if lower.contains("maximum energy shield") {
            add_stat(&mut stats, "energy_shield", val);
        }
    }

    stats
}

fn open_slots(summary: Option<&AffixSlotSummary>) -> (f64, f64) {
    let Some(affix) = summary else {
        return (0.0, 0.0);
    };
    let open_p = affix.prefixes_max.saturating_sub(affix.prefixes_used) as f64;
    let open_s = affix.suffixes_max.saturating_sub(affix.suffixes_used) as f64;
    (open_p, open_s)
}

pub fn compare_items(
    slot: EquipmentSlot,
    equipped: Option<&ParsedItem>,
    candidate: &ParsedItem,
    profile: &StatWeightProfile,
) -> GearDiffResult {
    let equipped_stats = equipped.map(extract_item_stats).unwrap_or_default();
    let candidate_stats = extract_item_stats(candidate);

    let mut keys: BTreeSet<String> = BTreeSet::new();
    keys.extend(equipped_stats.keys().cloned());
    keys.extend(candidate_stats.keys().cloned());

    let mut stat_deltas: Vec<StatDelta> = Vec::new();
    let mut equipped_score = 0.0;
    let mut candidate_score = 0.0;

    for key in keys {
        let eq = *equipped_stats.get(&key).unwrap_or(&0.0);
        let cand = *candidate_stats.get(&key).unwrap_or(&0.0);
        let delta = cand - eq;
        let weight = profile.weights.get(&key).copied().unwrap_or(0.0);
        equipped_score += eq * weight;
        candidate_score += cand * weight;

        if delta.abs() > 1e-6 || (weight != 0.0 && (eq != 0.0 || cand != 0.0)) {
            stat_deltas.push(StatDelta {
                stat_key: key.clone(),
                label: stat_label(&key),
                equipped_value: round2(eq),
                candidate_value: round2(cand),
                delta: round2(delta),
                weighted_score_delta: round2(delta * weight),
            });
        }
    }

    let (eq_open_p, eq_open_s) = open_slots(equipped.and_then(|i| i.affix_summary.as_ref()));
    let (cand_open_p, cand_open_s) = open_slots(candidate.affix_summary.as_ref());

    if (cand_open_p - eq_open_p).abs() > 1e-6 && profile.open_prefix_value != 0.0 {
        let delta = cand_open_p - eq_open_p;
        equipped_score += eq_open_p * profile.open_prefix_value;
        candidate_score += cand_open_p * profile.open_prefix_value;
        stat_deltas.push(StatDelta {
            stat_key: "open_prefixes".to_string(),
            label: stat_label("open_prefixes"),
            equipped_value: eq_open_p,
            candidate_value: cand_open_p,
            delta,
            weighted_score_delta: round2(delta * profile.open_prefix_value),
        });
    } else {
        equipped_score += eq_open_p * profile.open_prefix_value;
        candidate_score += cand_open_p * profile.open_prefix_value;
    }

    if (cand_open_s - eq_open_s).abs() > 1e-6 && profile.open_suffix_value != 0.0 {
        let delta = cand_open_s - eq_open_s;
        equipped_score += eq_open_s * profile.open_suffix_value;
        candidate_score += cand_open_s * profile.open_suffix_value;
        stat_deltas.push(StatDelta {
            stat_key: "open_suffixes".to_string(),
            label: stat_label("open_suffixes"),
            equipped_value: eq_open_s,
            candidate_value: cand_open_s,
            delta,
            weighted_score_delta: round2(delta * profile.open_suffix_value),
        });
    } else {
        equipped_score += eq_open_s * profile.open_suffix_value;
        candidate_score += cand_open_s * profile.open_suffix_value;
    }

    stat_deltas.sort_by(|a, b| {
        b.weighted_score_delta
            .abs()
            .partial_cmp(&a.weighted_score_delta.abs())
            .unwrap_or(std::cmp::Ordering::Equal)
            .then_with(|| a.label.cmp(&b.label))
    });

    let total_delta_score = round2(candidate_score - equipped_score);
    let verdict = if total_delta_score > SIDEGRADE_THRESHOLD {
        "upgrade"
    } else if total_delta_score < -SIDEGRADE_THRESHOLD {
        "downgrade"
    } else {
        "sidegrade"
    }
    .to_string();

    GearDiffResult {
        slot,
        profile_id: profile.id.clone(),
        equipped_score: round2(equipped_score),
        candidate_score: round2(candidate_score),
        total_delta_score,
        verdict,
        stat_deltas,
        affix_comparison: AffixComparison {
            equipped: equipped.and_then(|i| i.affix_summary.clone()),
            candidate: candidate.affix_summary.clone(),
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gear_compare::profiles::default_profile;
    use crate::item_parser::parse_item;

    #[test]
    fn computes_upgrade_downgrade_sidegrade_and_empty_slot() {
        let profile = default_profile();
        let strong_ring = parse_item(include_str!(
            "../../../fixtures/items/rare_ring_advanced.txt"
        ))
        .unwrap();
        let weak_ring = parse_item(
            "Item Class: Rings\nRarity: Rare\nWeak Band\nIron Ring\n--------\nItem Level: 40\n--------\n+20 to maximum Life\n",
        )
        .unwrap();

        let empty_diff = compare_items(EquipmentSlot::Ring1, None, &strong_ring, &profile);
        assert_eq!(empty_diff.verdict, "upgrade");
        assert!(empty_diff.total_delta_score > 0.0);

        let upgrade = compare_items(
            EquipmentSlot::Ring1,
            Some(&weak_ring),
            &strong_ring,
            &profile,
        );
        assert_eq!(upgrade.verdict, "upgrade");
        assert!(upgrade.total_delta_score > 50.0);

        let downgrade = compare_items(
            EquipmentSlot::Ring1,
            Some(&strong_ring),
            &weak_ring,
            &profile,
        );
        assert_eq!(downgrade.verdict, "downgrade");
        assert!(downgrade.total_delta_score < -50.0);

        let sidegrade = compare_items(
            EquipmentSlot::Ring1,
            Some(&strong_ring),
            &strong_ring,
            &profile,
        );
        assert_eq!(sidegrade.verdict, "sidegrade");
        assert_eq!(sidegrade.total_delta_score, 0.0);
    }

    #[test]
    fn compares_weapon_dps_and_respects_custom_weights() {
        let mut profile = default_profile();
        let xbow = parse_item(include_str!("../../../fixtures/items/rare_crossbow.txt")).unwrap();

        let diff = compare_items(EquipmentSlot::WeaponMain, None, &xbow, &profile);
        let dps_row = diff
            .stat_deltas
            .iter()
            .find(|d| d.stat_key == "weapon_total_dps")
            .expect("weapon_total_dps row");
        assert!((dps_row.candidate_value - 353.1).abs() < 0.1);

        profile.weights.insert("weapon_total_dps".to_string(), 2.0);
        let boosted = compare_items(EquipmentSlot::WeaponMain, None, &xbow, &profile);
        assert!(boosted.candidate_score > diff.candidate_score);
    }
}
