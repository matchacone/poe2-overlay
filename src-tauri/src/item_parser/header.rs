use super::{DefenseStats, ItemRarity, ParseError, WeaponStats};

const SECTION_SEPARATOR: &str = "--------";

#[derive(Debug, Clone)]
pub struct HeaderParseOutput {
    pub sections: Vec<Vec<String>>,
    pub item_class: String,
    pub rarity: ItemRarity,
    pub raw_rarity_is_rare: bool,
    pub raw_rarity_is_magic: bool,
    pub name: Option<String>,
    pub base_type: String,
    pub item_level: Option<u16>,
    pub quality: Option<u8>,
    pub stack_size: Option<(u32, u32)>,
    pub sockets: u8,
    pub corrupted: bool,
    pub unidentified: bool,
    pub weapon_stats: Option<WeaponStats>,
    pub defense_stats: Option<DefenseStats>,
}

/// Splits raw clipboard text into trimmed, non-empty sections delimited by `--------`.
pub fn split_sections(raw_text: &str) -> Vec<Vec<String>> {
    let normalized = raw_text.replace("\r\n", "\n").replace('\r', "\n");
    let mut sections: Vec<Vec<String>> = Vec::new();
    let mut current: Vec<String> = Vec::new();

    for raw_line in normalized.split('\n') {
        let line = raw_line.trim();
        if line == SECTION_SEPARATOR {
            if !current.is_empty() {
                sections.push(current);
                current = Vec::new();
            }
            continue;
        }
        if !line.is_empty() {
            current.push(line.to_string());
        }
    }

    if !current.is_empty() {
        sections.push(current);
    }

    sections
}

fn round2(value: f64) -> f64 {
    (value * 100.0).round() / 100.0
}

fn strip_annotations(raw: &str) -> &str {
    raw.split('(').next().unwrap_or(raw).trim()
}

fn parse_u32_with_commas(raw: &str) -> Option<u32> {
    let cleaned: String = strip_annotations(raw)
        .chars()
        .filter(|ch| ch.is_ascii_digit())
        .collect();
    if cleaned.is_empty() {
        return None;
    }
    cleaned.parse::<u32>().ok()
}

fn parse_f64_leading(raw: &str) -> Option<f64> {
    let cleaned = strip_annotations(raw)
        .trim_end_matches('%')
        .trim_start_matches('+')
        .replace(',', "");
    let token = cleaned.split_whitespace().next()?;
    token.parse::<f64>().ok()
}

fn parse_damage_range(raw: &str) -> Option<(f64, f64)> {
    let cleaned = strip_annotations(raw).replace(',', "");
    let (min_s, max_s) = cleaned.split_once('-')?;
    let min = min_s.trim().parse::<f64>().ok()?;
    let max = max_s.trim().parse::<f64>().ok()?;
    Some((min, max))
}

fn parse_damage_ranges_sum(raw: &str) -> f64 {
    raw.split(',')
        .filter_map(parse_damage_range)
        .map(|(min, max)| (min + max) / 2.0)
        .sum()
}

fn parse_stack_size(raw: &str) -> Option<(u32, u32)> {
    let (cur_s, max_s) = strip_annotations(raw).split_once('/')?;
    let current = parse_u32_with_commas(cur_s)?;
    let max = parse_u32_with_commas(max_s)?;
    Some((current, max))
}

fn count_sockets(raw: &str) -> u8 {
    raw.split(|ch: char| ch.is_whitespace() || ch == '-')
        .filter(|token| {
            matches!(
                token.to_ascii_uppercase().as_str(),
                "S" | "R" | "G" | "B" | "W" | "A"
            )
        })
        .count() as u8
}

fn map_rarity(item_class: &str, raw_rarity: &str) -> (ItemRarity, bool, bool) {
    let lower_class = item_class.to_ascii_lowercase();
    let lower_rarity = raw_rarity.trim().to_ascii_lowercase();

    let raw_is_rare = lower_rarity == "rare";
    let raw_is_magic = lower_rarity == "magic";

    let base_rarity = match lower_rarity.as_str() {
        "normal" => ItemRarity::Normal,
        "magic" => ItemRarity::Magic,
        "rare" => ItemRarity::Rare,
        "unique" => ItemRarity::Unique,
        "currency" => ItemRarity::Currency,
        "gem" => ItemRarity::Gem,
        "divination card" => ItemRarity::DivinationCard,
        _ => ItemRarity::Unknown,
    };

    let rarity = if lower_class.contains("waystone") {
        ItemRarity::Waystone
    } else if lower_class.contains("divination card") {
        ItemRarity::DivinationCard
    } else if lower_class.contains("gem") && base_rarity == ItemRarity::Unknown {
        ItemRarity::Gem
    } else if lower_class.contains("currency") && base_rarity == ItemRarity::Unknown {
        ItemRarity::Currency
    } else {
        base_rarity
    };

    (rarity, raw_is_rare, raw_is_magic)
}

pub fn parse_header_and_properties(raw_text: &str) -> Result<HeaderParseOutput, ParseError> {
    let sections = split_sections(raw_text);
    let Some(header) = sections.first() else {
        return Err(ParseError::NotAnItem);
    };

    let Some(first_line) = header.first() else {
        return Err(ParseError::NotAnItem);
    };

    let Some(raw_item_class) = first_line.strip_prefix("Item Class:") else {
        return Err(ParseError::NotAnItem);
    };
    let item_class = raw_item_class.trim().to_string();
    if item_class.is_empty() {
        return Err(ParseError::MalformedHeader(
            "empty Item Class value".to_string(),
        ));
    }

    let raw_rarity = header
        .iter()
        .find_map(|line| line.strip_prefix("Rarity:").map(str::trim))
        .ok_or_else(|| ParseError::MalformedHeader("missing Rarity line".to_string()))?;

    let (rarity, raw_rarity_is_rare, raw_rarity_is_magic) = map_rarity(&item_class, raw_rarity);

    let title_lines: Vec<&str> = header
        .iter()
        .map(String::as_str)
        .filter(|line| !line.starts_with("Item Class:") && !line.starts_with("Rarity:"))
        .collect();

    if title_lines.is_empty() {
        return Err(ParseError::MalformedHeader(
            "missing item name/base type lines".to_string(),
        ));
    }

    let (name, base_type) = if title_lines.len() >= 2 {
        (Some(title_lines[0].to_string()), title_lines[1].to_string())
    } else {
        (None, title_lines[0].to_string())
    };

    let mut item_level: Option<u16> = None;
    let mut quality: Option<u8> = None;
    let mut stack_size: Option<(u32, u32)> = None;
    let mut sockets: u8 = 0;
    let mut corrupted = false;
    let mut unidentified = false;

    let mut phys_avg: Option<f64> = None;
    let mut elem_avg: f64 = 0.0;
    let mut has_elem = false;
    let mut chaos_avg: Option<f64> = None;
    let mut crit_chance: Option<f64> = None;
    let mut attacks_per_second: Option<f64> = None;

    let mut armour: Option<u32> = None;
    let mut evasion: Option<u32> = None;
    let mut energy_shield: Option<u32> = None;
    let mut block_chance: Option<u8> = None;
    let mut spirit: Option<u32> = None;

    for section in sections.iter().skip(1) {
        let is_requirements = section.first().is_some_and(|line| {
            line.eq_ignore_ascii_case("Requirements:") || line.starts_with("Requires:")
        });
        if is_requirements {
            continue;
        }

        for line in section {
            if line.eq_ignore_ascii_case("Corrupted") {
                corrupted = true;
                continue;
            }
            if line.eq_ignore_ascii_case("Unidentified") {
                unidentified = true;
                continue;
            }

            if let Some(val) = line.strip_prefix("Item Level:") {
                item_level = parse_u32_with_commas(val).and_then(|v| u16::try_from(v).ok());
            } else if let Some(val) = line.strip_prefix("Quality:") {
                quality = parse_u32_with_commas(val).and_then(|v| u8::try_from(v).ok());
            } else if let Some(val) = line.strip_prefix("Stack Size:") {
                stack_size = parse_stack_size(val);
            } else if let Some(val) = line.strip_prefix("Sockets:") {
                sockets = count_sockets(val);
            } else if let Some(val) = line.strip_prefix("Physical Damage:") {
                phys_avg = parse_damage_range(val).map(|(min, max)| (min + max) / 2.0);
            } else if let Some(val) = line.strip_prefix("Elemental Damage:") {
                let sum = parse_damage_ranges_sum(val);
                if sum > 0.0 {
                    elem_avg += sum;
                    has_elem = true;
                }
            } else if let Some(val) = line.strip_prefix("Chaos Damage:") {
                chaos_avg = parse_damage_range(val).map(|(min, max)| (min + max) / 2.0);
            } else if let Some(val) = line
                .strip_prefix("Critical Hit Chance:")
                .or_else(|| line.strip_prefix("Critical Strike Chance:"))
            {
                crit_chance = parse_f64_leading(val);
            } else if let Some(val) = line.strip_prefix("Attacks per Second:") {
                attacks_per_second = parse_f64_leading(val);
            } else if let Some(val) = line.strip_prefix("Armour:") {
                armour = parse_u32_with_commas(val);
            } else if let Some(val) = line
                .strip_prefix("Evasion Rating:")
                .or_else(|| line.strip_prefix("Evasion:"))
            {
                evasion = parse_u32_with_commas(val);
            } else if let Some(val) = line.strip_prefix("Energy Shield:") {
                energy_shield = parse_u32_with_commas(val);
            } else if let Some(val) = line
                .strip_prefix("Block chance:")
                .or_else(|| line.strip_prefix("Chance to Block:"))
            {
                block_chance = parse_u32_with_commas(val).and_then(|v| u8::try_from(v).ok());
            } else if let Some(val) = line.strip_prefix("Spirit:") {
                spirit = parse_u32_with_commas(val);
            }
        }
    }

    let weapon_stats = attacks_per_second
        .filter(|aps| *aps > 0.0 && (phys_avg.is_some() || has_elem || chaos_avg.is_some()))
        .map(|aps| {
            let physical_dps = round2(phys_avg.unwrap_or(0.0) * aps);
            let elemental_dps = round2(if has_elem { elem_avg * aps } else { 0.0 });
            let chaos_dps = round2(chaos_avg.unwrap_or(0.0) * aps);
            let total_dps = round2(physical_dps + elemental_dps + chaos_dps);
            WeaponStats {
                physical_dps,
                elemental_dps,
                chaos_dps,
                total_dps,
                crit_chance: crit_chance.unwrap_or(0.0),
                attacks_per_second: aps,
            }
        });

    let defense_stats = if armour.is_some()
        || evasion.is_some()
        || energy_shield.is_some()
        || block_chance.is_some()
        || spirit.is_some()
    {
        Some(DefenseStats {
            armour,
            evasion,
            energy_shield,
            block_chance,
            spirit,
        })
    } else {
        None
    };

    Ok(HeaderParseOutput {
        sections,
        item_class,
        rarity,
        raw_rarity_is_rare,
        raw_rarity_is_magic,
        name,
        base_type,
        item_level,
        quality,
        stack_size,
        sockets,
        corrupted,
        unidentified,
        weapon_stats,
        defense_stats,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_non_item_text_with_not_an_item_error() {
        let err = parse_header_and_properties("hello world").expect_err("must reject");
        assert!(matches!(err, ParseError::NotAnItem));
    }

    #[test]
    fn parses_currency_stack_size_and_rarity() {
        let raw = "Item Class: Stackable Currency\nRarity: Currency\nDivine Orb\n--------\nStack Size: 1,200/5,000\n";
        let out = parse_header_and_properties(raw).expect("parse currency");
        assert_eq!(out.item_class, "Stackable Currency");
        assert_eq!(out.rarity, ItemRarity::Currency);
        assert_eq!(out.name, None);
        assert_eq!(out.base_type, "Divine Orb");
        assert_eq!(out.stack_size, Some((1200, 5000)));
        assert!(out.weapon_stats.is_none());
        assert!(out.defense_stats.is_none());
    }

    #[test]
    fn computes_weapon_dps_across_physical_elemental_and_chaos_ranges() {
        let raw = "\
Item Class: Crossbows
Rarity: Rare
Blight Volley
Dyad Crossbow
--------
Quality: +20% (augmented)
Physical Damage: 86-152 (augmented)
Elemental Damage: 24-48 (augmented), 18-62 (augmented)
Chaos Damage: 12-26 (augmented)
Critical Hit Chance: 6.20% (augmented)
Attacks per Second: 1.65 (augmented)
--------
Sockets: S S
--------
Item Level: 82
";
        let out = parse_header_and_properties(raw).expect("parse weapon");
        assert_eq!(out.sockets, 2);
        assert_eq!(out.quality, Some(20));
        assert_eq!(out.item_level, Some(82));

        let stats = out.weapon_stats.expect("weapon stats");
        assert!((stats.physical_dps - 196.35).abs() < 0.01);
        assert!((stats.elemental_dps - 125.4).abs() < 0.01);
        assert!((stats.chaos_dps - 31.35).abs() < 0.01);
        assert!((stats.total_dps - 353.1).abs() < 0.01);
        assert!((stats.crit_chance - 6.2).abs() < 0.01);
        assert!((stats.attacks_per_second - 1.65).abs() < 0.01);
    }

    #[test]
    fn parses_defense_stats_including_block_and_spirit() {
        let raw = "\
Item Class: Shields
Rarity: Rare
Iron Guard
Tower Shield
--------
Armour: 420 (augmented)
Evasion Rating: 110
Energy Shield: 80
Block chance: 28% (augmented)
Spirit: 30
--------
Corrupted
";
        let out = parse_header_and_properties(raw).expect("parse shield");
        assert!(out.corrupted);
        let def = out.defense_stats.expect("defense stats");
        assert_eq!(def.armour, Some(420));
        assert_eq!(def.evasion, Some(110));
        assert_eq!(def.energy_shield, Some(80));
        assert_eq!(def.block_chance, Some(28));
        assert_eq!(def.spirit, Some(30));
    }

    #[test]
    fn detects_waystone_rarity_while_retaining_raw_rare_flag() {
        let raw = "Item Class: Waystones\nRarity: Rare\nDread Passage\nWaystone (Tier 15)\n--------\nItem Level: 81\n";
        let out = parse_header_and_properties(raw).expect("parse waystone");
        assert_eq!(out.rarity, ItemRarity::Waystone);
        assert!(out.raw_rarity_is_rare);
        assert!(!out.raw_rarity_is_magic);
    }
}
