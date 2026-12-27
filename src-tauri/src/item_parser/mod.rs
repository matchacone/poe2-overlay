pub mod affixes;
pub mod clipboard;
pub mod fixtures;
pub mod header;

use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum ParseError {
    #[error("clipboard does not contain a PoE 2 item (missing 'Item Class:' header)")]
    NotAnItem,
    #[error("no Path of Exile 2 item found under cursor")]
    NoItemUnderCursor,
    #[error("unsupported or truncated item block: {0}")]
    MalformedHeader(String),
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum ItemRarity {
    Normal,
    Magic,
    Rare,
    Unique,
    Currency,
    Gem,
    Waystone,
    DivinationCard,
    Unknown,
}

#[derive(Debug, Default, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum ModKind {
    Implicit,
    #[default]
    Explicit,
    Enchant,
    Rune,
    Desecrated,
    Corrupted,
    GrantedSkill,
    Unknown,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ItemMod {
    pub raw_text: String,
    pub normalized_template: String,
    pub values: Vec<f64>,
    pub kind: ModKind,
    pub is_prefix: Option<bool>,
    pub tier: Option<u8>,
    pub mod_family: Option<String>,
    pub tags: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct AffixSlotSummary {
    pub prefixes_used: u8,
    pub prefixes_max: u8,
    pub suffixes_used: u8,
    pub suffixes_max: u8,
    pub is_estimated: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct WeaponStats {
    pub physical_dps: f64,
    pub elemental_dps: f64,
    pub chaos_dps: f64,
    pub total_dps: f64,
    pub crit_chance: f64,
    pub attacks_per_second: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct DefenseStats {
    pub armour: Option<u32>,
    pub evasion: Option<u32>,
    pub energy_shield: Option<u32>,
    pub block_chance: Option<u8>,
    pub spirit: Option<u32>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ParsedItem {
    pub raw_text: String,
    pub item_class: String,
    pub rarity: ItemRarity,
    pub name: Option<String>,
    pub base_type: String,
    pub item_level: Option<u16>,
    pub quality: Option<u8>,
    pub stack_size: Option<(u32, u32)>,
    pub sockets: u8,
    pub corrupted: bool,
    pub unidentified: bool,
    pub advanced_data_present: bool,
    pub weapon_stats: Option<WeaponStats>,
    pub defense_stats: Option<DefenseStats>,
    pub mods: Vec<ItemMod>,
    pub affix_summary: Option<AffixSlotSummary>,
}

/// Parses a raw Path of Exile 2 clipboard text block into a structured `ParsedItem`.
pub fn parse_item(raw_text: &str) -> Result<ParsedItem, ParseError> {
    let header_data = header::parse_header_and_properties(raw_text)?;
    let (mods, advanced_data_present, affix_summary) = affixes::parse_mods_and_affixes(
        &header_data.sections,
        header_data.rarity,
        header_data.raw_rarity_is_rare,
        header_data.raw_rarity_is_magic,
        header_data.unidentified,
    );

    Ok(ParsedItem {
        raw_text: raw_text.to_string(),
        item_class: header_data.item_class,
        rarity: header_data.rarity,
        name: header_data.name,
        base_type: header_data.base_type,
        item_level: header_data.item_level,
        quality: header_data.quality,
        stack_size: header_data.stack_size,
        sockets: header_data.sockets,
        corrupted: header_data.corrupted,
        unidentified: header_data.unidentified,
        advanced_data_present,
        weapon_stats: header_data.weapon_stats,
        defense_stats: header_data.defense_stats,
        mods,
        affix_summary,
    })
}
