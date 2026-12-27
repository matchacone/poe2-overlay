use super::{AffixSlotSummary, ItemMod, ItemRarity, ModKind};

#[derive(Debug, Clone, Default)]
struct ModHeaderMeta {
    kind: ModKind,
    is_prefix: Option<bool>,
    tier: Option<u8>,
    tags: Vec<String>,
}

const PROPERTY_PREFIXES: [&str; 25] = [
    "Item Class:",
    "Rarity:",
    "Quality:",
    "Physical Damage:",
    "Elemental Damage:",
    "Chaos Damage:",
    "Critical Hit Chance:",
    "Critical Strike Chance:",
    "Attacks per Second:",
    "Reload Time:",
    "Armour:",
    "Evasion Rating:",
    "Evasion:",
    "Energy Shield:",
    "Block chance:",
    "Chance to Block:",
    "Spirit:",
    "Stack Size:",
    "Sockets:",
    "Item Level:",
    "Waystone Tier:",
    "Level:",
    "Recovers ",
    "Consumes ",
    "Currently has ",
];

const STANDALONE_SKIP_LINES: [&str; 7] = [
    "Corrupted",
    "Unidentified",
    "Mirrored",
    "Note:",
    "Right click this item",
    "Right click to drink",
    "Place into a Skill Socket",
];

fn is_property_line(line: &str) -> bool {
    if line.starts_with("Requirements:")
        || line.starts_with("Requires:")
        || line.starts_with("Cost:")
        || line.starts_with("Cast Time:")
        || line.starts_with("Note:")
    {
        return true;
    }
    PROPERTY_PREFIXES
        .iter()
        .any(|prefix| line.starts_with(prefix))
}

fn is_metadata_section(section: &[String]) -> bool {
    if section.is_empty() {
        return true;
    }
    if section[0].eq_ignore_ascii_case("Requirements:") || section[0].starts_with("Requires:") {
        return true;
    }
    section.iter().all(|line| {
        is_property_line(line)
            || STANDALONE_SKIP_LINES
                .iter()
                .any(|skip| line.eq_ignore_ascii_case(skip) || line.starts_with(skip))
    })
}

fn is_single_skip_line(line: &str) -> bool {
    STANDALONE_SKIP_LINES
        .iter()
        .any(|skip| line.eq_ignore_ascii_case(skip) || line.starts_with(skip))
}

/// Parses a `Ctrl+Alt+C` header like:
/// `{ Prefix Modifier "Athlete's" (Tier: 1) — Life }`
fn parse_advanced_header(line: &str) -> Option<ModHeaderMeta> {
    let trimmed = line.trim();
    if !trimmed.starts_with('{') || !trimmed.ends_with('}') {
        return None;
    }

    let inner = trimmed[1..trimmed.len() - 1].trim();
    let (head, tags_part) = if let Some((h, t)) = inner.split_once('—') {
        (h.trim(), Some(t.trim()))
    } else if let Some((h, t)) = inner.split_once("--") {
        (h.trim(), Some(t.trim()))
    } else {
        (inner, None)
    };

    let head_lower = head.to_ascii_lowercase();
    let kind = if head_lower.contains("implicit") {
        ModKind::Implicit
    } else if head_lower.contains("desecrated") {
        ModKind::Desecrated
    } else if head_lower.contains("enchant") {
        ModKind::Enchant
    } else if head_lower.contains("rune") {
        ModKind::Rune
    } else if head_lower.contains("corrupted") {
        ModKind::Corrupted
    } else {
        ModKind::Explicit
    };

    let is_prefix = if head_lower.contains("prefix") {
        Some(true)
    } else if head_lower.contains("suffix") {
        Some(false)
    } else {
        None
    };

    let tier = parse_tier_from_header(head);

    let tags = tags_part
        .map(|part| {
            part.split(',')
                .map(str::trim)
                .filter(|t| !t.is_empty())
                .map(str::to_string)
                .collect::<Vec<_>>()
        })
        .unwrap_or_default();

    Some(ModHeaderMeta {
        kind,
        is_prefix,
        tier,
        tags,
    })
}

fn parse_tier_from_header(head: &str) -> Option<u8> {
    let lower = head.to_ascii_lowercase();
    let idx = lower.find("tier:")?;
    let after = &head[idx + 5..];
    let digits: String = after
        .trim_start()
        .chars()
        .take_while(|ch| ch.is_ascii_digit())
        .collect();
    digits.parse::<u8>().ok()
}

/// Removes trailing tags such as `(implicit)`, `(rune)`, `(desecrated)`, returning clean text and override kind.
fn strip_trailing_kind_tag(raw_line: &str) -> (String, Option<ModKind>) {
    let mut text = raw_line.trim().to_string();
    let mut detected_kind: Option<ModKind> = None;

    loop {
        let lower = text.to_ascii_lowercase();
        if let Some(stripped) = strip_suffix_ci(&text, &lower, "(implicit)") {
            text = stripped;
            detected_kind.get_or_insert(ModKind::Implicit);
        } else if let Some(stripped) = strip_suffix_ci(&text, &lower, "(rune)") {
            text = stripped;
            detected_kind.get_or_insert(ModKind::Rune);
        } else if let Some(stripped) = strip_suffix_ci(&text, &lower, "(enchant)") {
            text = stripped;
            detected_kind.get_or_insert(ModKind::Enchant);
        } else if let Some(stripped) = strip_suffix_ci(&text, &lower, "(desecrated)") {
            text = stripped;
            detected_kind.get_or_insert(ModKind::Desecrated);
        } else if let Some(stripped) = strip_suffix_ci(&text, &lower, "(corrupted)") {
            text = stripped;
            detected_kind.get_or_insert(ModKind::Corrupted);
        } else if let Some(stripped) = strip_suffix_ci(&text, &lower, "(augmented)") {
            text = stripped;
        } else if let Some(stripped) = strip_suffix_ci(&text, &lower, "(fractured)") {
            text = stripped;
        } else {
            break;
        }
    }

    (text, detected_kind)
}

fn strip_suffix_ci(original: &str, lower: &str, tag: &str) -> Option<String> {
    if lower.ends_with(tag) {
        let new_len = original.len() - tag.len();
        Some(original[..new_len].trim_end().to_string())
    } else {
        None
    }
}

/// Strips inline `Ctrl+Alt+C` roll ranges such as `+92(80-99) to maximum Life` -> `+92 to maximum Life`.
fn strip_inline_roll_ranges(text: &str) -> String {
    let bytes = text.as_bytes();
    let mut out = String::with_capacity(text.len());
    let mut i = 0;

    while i < bytes.len() {
        if bytes[i] == b'(' {
            if let Some(rel_end) = text[i..].find(')') {
                let inner = &text[i + 1..i + rel_end];
                if is_roll_range_inner(inner) {
                    i += rel_end + 1;
                    continue;
                }
            }
        }
        let ch = text[i..].chars().next().unwrap_or('\0');
        out.push(ch);
        i += ch.len_utf8();
    }

    out
}

fn is_roll_range_inner(inner: &str) -> bool {
    let trimmed = inner.trim();
    if trimmed.is_empty() {
        return false;
    }
    let Some((left, right)) = trimmed.split_once('-') else {
        return false;
    };
    let is_num = |s: &str| {
        let clean = s.trim();
        !clean.is_empty()
            && clean
                .chars()
                .all(|ch| ch.is_ascii_digit() || ch == '.' || ch == '+')
    };
    is_num(left) && is_num(right)
}

/// Replaces numeric values with `#` and returns `(normalized_template, extracted_values)`.
pub fn normalize_mod_text(raw_line: &str) -> (String, Vec<f64>) {
    let (without_tag, _) = strip_trailing_kind_tag(raw_line);
    let cleaned = strip_inline_roll_ranges(&without_tag);

    let mut template = String::with_capacity(cleaned.len());
    let mut values = Vec::new();
    let chars: Vec<char> = cleaned.chars().collect();
    let mut i = 0;

    while i < chars.len() {
        if chars[i].is_ascii_digit() {
            let start = i;
            i += 1;
            while i < chars.len() && (chars[i].is_ascii_digit() || chars[i] == '.') {
                i += 1;
            }
            let num_str: String = chars[start..i].iter().collect();
            if let Ok(val) = num_str.parse::<f64>() {
                values.push(val);
            }
            template.push('#');
        } else {
            template.push(chars[i]);
            i += 1;
        }
    }

    (template.trim().to_string(), values)
}

fn infer_mod_family(template: &str, tags: &[String]) -> Option<String> {
    let lower_tpl = template.to_ascii_lowercase();
    let has_tag = |needle: &str| tags.iter().any(|t| t.eq_ignore_ascii_case(needle));

    if lower_tpl.contains("fire resistance") || (has_tag("Fire") && has_tag("Resistance")) {
        return Some("FireResistance".to_string());
    }
    if lower_tpl.contains("cold resistance") || (has_tag("Cold") && has_tag("Resistance")) {
        return Some("ColdResistance".to_string());
    }
    if lower_tpl.contains("lightning resistance") || (has_tag("Lightning") && has_tag("Resistance"))
    {
        return Some("LightningResistance".to_string());
    }
    if lower_tpl.contains("chaos resistance") || (has_tag("Chaos") && has_tag("Resistance")) {
        return Some("ChaosResistance".to_string());
    }
    if lower_tpl.contains("maximum life") || has_tag("Life") {
        return Some("Life".to_string());
    }
    if lower_tpl.contains("maximum mana") || has_tag("Mana") {
        return Some("Mana".to_string());
    }
    if lower_tpl.contains("energy shield") {
        return Some("EnergyShield".to_string());
    }
    if lower_tpl.contains("evasion") {
        return Some("Evasion".to_string());
    }
    if lower_tpl.contains("armour") {
        return Some("Armour".to_string());
    }
    if lower_tpl.contains("spirit") {
        return Some("Spirit".to_string());
    }
    if lower_tpl.contains("attack speed") {
        return Some("AttackSpeed".to_string());
    }
    if lower_tpl.contains("movement speed") {
        return Some("MovementSpeed".to_string());
    }
    if lower_tpl.contains("physical damage") {
        return Some("PhysicalDamage".to_string());
    }
    if lower_tpl.contains("critical") {
        return Some("Critical".to_string());
    }
    if lower_tpl.contains("strength")
        || lower_tpl.contains("dexterity")
        || lower_tpl.contains("intelligence")
        || lower_tpl.contains("all attributes")
    {
        return Some("Attributes".to_string());
    }
    None
}

/// Best-effort prefix/suffix guess for plain `Ctrl+C` explicit mods (always paired with `is_estimated = true`).
fn estimate_prefix_for_plain_mod(template: &str) -> Option<bool> {
    let lower = template.to_ascii_lowercase();
    let is_prefix = lower.contains("maximum life")
        || lower.contains("maximum mana")
        || lower.contains("maximum energy shield")
        || lower.contains("increased physical damage")
        || lower.contains("adds # to #")
        || lower.contains("increased movement speed")
        || lower.contains("increased armour")
        || lower.contains("increased evasion")
        || lower.contains("increased energy shield")
        || lower.contains("increased elemental damage")
        || lower.contains("increased spell damage")
        || lower.contains("to spirit");

    if is_prefix {
        return Some(true);
    }

    let is_suffix = lower.contains("resistance")
        || lower.contains("attack speed")
        || lower.contains("cast speed")
        || lower.contains("critical damage")
        || lower.contains("critical hit chance")
        || lower.contains("to strength")
        || lower.contains("to dexterity")
        || lower.contains("to intelligence")
        || lower.contains("to all attributes")
        || lower.contains("accuracy")
        || lower.contains("life regeneration")
        || lower.contains("rarity of items");

    if is_suffix {
        return Some(false);
    }

    None
}

fn is_probably_flavor_text(section: &[String], rarity: ItemRarity, has_prior_mods: bool) -> bool {
    if !has_prior_mods || !matches!(rarity, ItemRarity::Unique | ItemRarity::DivinationCard) {
        return false;
    }
    section.iter().all(|line| {
        let lower = line.to_ascii_lowercase();
        !line.starts_with('{')
            && !line.contains('(')
            && !line.chars().any(|ch| ch.is_ascii_digit())
            && !lower.starts_with("grants skill:")
    })
}

/// Counts used vs. available prefix/suffix slots from parsed mod metadata.
pub fn summarize_affixes(mods: &[ItemMod], is_rare: bool, advanced: bool) -> AffixSlotSummary {
    let prefixes_used = mods
        .iter()
        .filter(|m| matches!(m.kind, ModKind::Explicit | ModKind::Desecrated))
        .filter(|m| m.is_prefix == Some(true))
        .count() as u8;
    let suffixes_used = mods
        .iter()
        .filter(|m| matches!(m.kind, ModKind::Explicit | ModKind::Desecrated))
        .filter(|m| m.is_prefix == Some(false))
        .count() as u8;
    let max_per_side = if is_rare { 3 } else { 1 };

    AffixSlotSummary {
        prefixes_used,
        prefixes_max: max_per_side,
        suffixes_used,
        suffixes_max: max_per_side,
        is_estimated: !advanced,
    }
}

pub fn parse_mods_and_affixes(
    sections: &[Vec<String>],
    rarity: ItemRarity,
    raw_rarity_is_rare: bool,
    raw_rarity_is_magic: bool,
    unidentified: bool,
) -> (Vec<ItemMod>, bool, Option<AffixSlotSummary>) {
    if unidentified || matches!(rarity, ItemRarity::Currency | ItemRarity::Gem) {
        return (Vec::new(), false, None);
    }

    let mut mods: Vec<ItemMod> = Vec::new();
    let mut advanced_data_present = false;
    let mut explicit_prefix_slots: u8 = 0;
    let mut explicit_suffix_slots: u8 = 0;

    for section in sections.iter().skip(1) {
        if is_metadata_section(section) {
            continue;
        }
        if is_probably_flavor_text(section, rarity, !mods.is_empty()) {
            continue;
        }

        let mut active_header: Option<ModHeaderMeta> = None;
        let mut counted_header_slot = false;

        for line in section {
            if is_single_skip_line(line) || is_property_line(line) {
                continue;
            }

            if let Some(meta) = parse_advanced_header(line) {
                advanced_data_present = true;
                active_header = Some(meta);
                counted_header_slot = false;
                continue;
            }

            if let Some(skill_text) = line.strip_prefix("Grants Skill:") {
                let (normalized_template, values) = normalize_mod_text(skill_text.trim());
                mods.push(ItemMod {
                    raw_text: line.to_string(),
                    normalized_template,
                    values,
                    kind: ModKind::GrantedSkill,
                    is_prefix: None,
                    tier: None,
                    mod_family: None,
                    tags: Vec::new(),
                });
                continue;
            }

            let (clean_text, trailing_kind) = strip_trailing_kind_tag(line);
            if clean_text.is_empty() {
                continue;
            }

            let (normalized_template, values) = normalize_mod_text(&clean_text);

            let (kind, is_prefix, tier, tags) = if let Some(ref meta) = active_header {
                let final_kind = if meta.kind == ModKind::Explicit {
                    trailing_kind.unwrap_or(ModKind::Explicit)
                } else {
                    meta.kind
                };

                if !counted_header_slot
                    && matches!(final_kind, ModKind::Explicit | ModKind::Desecrated)
                {
                    match meta.is_prefix {
                        Some(true) => {
                            explicit_prefix_slots = explicit_prefix_slots.saturating_add(1)
                        }
                        Some(false) => {
                            explicit_suffix_slots = explicit_suffix_slots.saturating_add(1)
                        }
                        None => {}
                    }
                    counted_header_slot = true;
                }

                (final_kind, meta.is_prefix, meta.tier, meta.tags.clone())
            } else {
                let final_kind = trailing_kind.unwrap_or(ModKind::Explicit);
                let guessed_prefix =
                    if matches!(final_kind, ModKind::Explicit | ModKind::Desecrated) {
                        estimate_prefix_for_plain_mod(&normalized_template)
                    } else {
                        None
                    };
                (final_kind, guessed_prefix, None, Vec::new())
            };

            let mod_family = infer_mod_family(&normalized_template, &tags);

            mods.push(ItemMod {
                raw_text: line.to_string(),
                normalized_template,
                values,
                kind,
                is_prefix,
                tier,
                mod_family,
                tags,
            });
        }
    }

    let affix_summary = if raw_rarity_is_rare || raw_rarity_is_magic {
        if advanced_data_present {
            let max_per_side = if raw_rarity_is_rare { 3 } else { 1 };
            Some(AffixSlotSummary {
                prefixes_used: explicit_prefix_slots,
                prefixes_max: max_per_side,
                suffixes_used: explicit_suffix_slots,
                suffixes_max: max_per_side,
                is_estimated: false,
            })
        } else {
            Some(summarize_affixes(&mods, raw_rarity_is_rare, false))
        }
    } else {
        None
    };

    (mods, advanced_data_present, affix_summary)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::item_parser::header::split_sections;

    #[test]
    fn normalizes_mods_and_strips_inline_roll_ranges() {
        let (tpl, vals) = normalize_mod_text("+92(80-99) to maximum Life");
        assert_eq!(tpl, "+# to maximum Life");
        assert_eq!(vals, vec![92.0]);

        let (tpl2, vals2) = normalize_mod_text("Adds 24(20-28) to 48(42-55) Fire Damage");
        assert_eq!(tpl2, "Adds # to # Fire Damage");
        assert_eq!(vals2, vec![24.0, 48.0]);

        let (tpl3, vals3) = normalize_mod_text("+26(20-30)% to Fire Resistance (implicit)");
        assert_eq!(tpl3, "+#% to Fire Resistance");
        assert_eq!(vals3, vec![26.0]);
    }

    #[test]
    fn parses_advanced_headers_tiers_and_deduplicates_hybrid_slots() {
        let raw = "\
Item Class: Rings
Rarity: Rare
Test Band
Ruby Ring
--------
Item Level: 82
--------
{ Prefix Modifier \"Hybrid\" (Tier: 1) — Physical, Accuracy }
+42(38-45) to Accuracy Rating
+15(12-18)% increased Physical Damage
{ Suffix Modifier \"of the Phoenix\" (Tier: 2) — Elemental, Fire, Resistance }
+34(31-35)% to Fire Resistance
{ Desecrated Suffix Modifier \"of the Abyss\" (Tier: 1) — Chaos, Resistance }
+23(20-27)% to Chaos Resistance (desecrated)
";
        let sections = split_sections(raw);
        let (mods, advanced, summary) =
            parse_mods_and_affixes(&sections, ItemRarity::Rare, true, false, false);

        assert!(advanced);
        assert_eq!(mods.len(), 4);
        assert_eq!(mods[0].tier, Some(1));
        assert_eq!(mods[0].is_prefix, Some(true));
        assert_eq!(mods[2].tier, Some(2));
        assert_eq!(mods[2].is_prefix, Some(false));
        assert_eq!(mods[2].mod_family.as_deref(), Some("FireResistance"));
        assert_eq!(mods[3].kind, ModKind::Desecrated);

        let affix = summary.expect("affix summary");
        assert_eq!(affix.prefixes_used, 1);
        assert_eq!(affix.prefixes_max, 3);
        assert_eq!(affix.suffixes_used, 2);
        assert_eq!(affix.suffixes_max, 3);
        assert!(!affix.is_estimated);
    }

    #[test]
    fn skips_flask_properties_requires_line_and_drink_help_text() {
        let raw = include_str!("../../../fixtures/items/magic_life_flask_advanced.txt");
        let sections = split_sections(raw);
        let (mods, advanced, summary) =
            parse_mods_and_affixes(&sections, ItemRarity::Magic, false, true, false);

        assert!(advanced);
        assert_eq!(
            mods.len(),
            2,
            "expected only the 2 flask affixes, got {mods:?}"
        );
        assert_eq!(mods[0].tier, Some(1));
        assert_eq!(mods[0].is_prefix, Some(true));
        assert_eq!(
            mods[0].normalized_template,
            "#% of Recovery applied Instantly"
        );
        assert_eq!(mods[1].tier, Some(5));
        assert_eq!(mods[1].is_prefix, Some(false));
        assert_eq!(mods[1].normalized_template, "#% increased maximum Charges");

        let affix = summary.expect("flask affix summary");
        assert_eq!(affix.prefixes_used, 1);
        assert_eq!(affix.prefixes_max, 1);
        assert_eq!(affix.suffixes_used, 1);
        assert_eq!(affix.suffixes_max, 1);
        assert!(!affix.is_estimated);
    }

    #[test]
    fn estimates_affixes_for_plain_ctrl_c_rare_items() {
        let raw = "\
Item Class: Rings
Rarity: Rare
Plain Ring
Iron Ring
--------
Item Level: 75
--------
+75 to maximum Life
+30% to Fire Resistance
+22% to Cold Resistance
";
        let sections = split_sections(raw);
        let (mods, advanced, summary) =
            parse_mods_and_affixes(&sections, ItemRarity::Rare, true, false, false);

        assert!(!advanced);
        assert_eq!(mods.len(), 3);
        let affix = summary.expect("affix summary");
        assert_eq!(affix.prefixes_used, 1);
        assert_eq!(affix.suffixes_used, 2);
        assert!(affix.is_estimated);
    }
}
