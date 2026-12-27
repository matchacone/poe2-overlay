pub mod diff;
pub mod profiles;
pub mod snapshots;

use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use crate::item_parser::{AffixSlotSummary, ParsedItem};

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "snake_case")]
pub enum EquipmentSlot {
    WeaponMain,
    WeaponOff,
    Helm,
    Body,
    Gloves,
    Boots,
    Belt,
    Amulet,
    Ring1,
    Ring2,
}

impl EquipmentSlot {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::WeaponMain => "weapon_main",
            Self::WeaponOff => "weapon_off",
            Self::Helm => "helm",
            Self::Body => "body",
            Self::Gloves => "gloves",
            Self::Boots => "boots",
            Self::Belt => "belt",
            Self::Amulet => "amulet",
            Self::Ring1 => "ring_1",
            Self::Ring2 => "ring_2",
        }
    }
}

pub fn infer_slot_from_item_class(item_class: &str) -> EquipmentSlot {
    let lower = item_class.to_ascii_lowercase();
    if lower.contains("shield")
        || lower.contains("quiver")
        || lower.contains("focus")
        || lower.contains("buckler")
    {
        EquipmentSlot::WeaponOff
    } else if lower.contains("helmet") || lower.contains("helm") {
        EquipmentSlot::Helm
    } else if lower.contains("body armour") {
        EquipmentSlot::Body
    } else if lower.contains("glove") {
        EquipmentSlot::Gloves
    } else if lower.contains("boot") {
        EquipmentSlot::Boots
    } else if lower.contains("belt") {
        EquipmentSlot::Belt
    } else if lower.contains("amulet") {
        EquipmentSlot::Amulet
    } else if lower.contains("ring") {
        EquipmentSlot::Ring1
    } else {
        EquipmentSlot::WeaponMain
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct GearSlotSnapshot {
    pub slot: EquipmentSlot,
    pub item: ParsedItem,
    pub saved_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct StatWeightProfile {
    pub id: String,
    pub name: String,
    pub description: String,
    pub version: u32,
    pub weights: HashMap<String, f64>,
    pub open_prefix_value: f64,
    pub open_suffix_value: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct StatDelta {
    pub stat_key: String,
    pub label: String,
    pub equipped_value: f64,
    pub candidate_value: f64,
    pub delta: f64,
    pub weighted_score_delta: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct AffixComparison {
    pub equipped: Option<AffixSlotSummary>,
    pub candidate: Option<AffixSlotSummary>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct GearDiffResult {
    pub slot: EquipmentSlot,
    pub profile_id: String,
    pub equipped_score: f64,
    pub candidate_score: f64,
    pub total_delta_score: f64,
    pub verdict: String,
    pub stat_deltas: Vec<StatDelta>,
    pub affix_comparison: AffixComparison,
}
