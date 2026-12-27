use std::fs;
use std::path::Path;

use poe2_overlay_lib::item_parser::{parse_item, ItemRarity, ModKind};

#[test]
fn parses_all_checked_in_item_fixtures() {
    let fixture_dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../fixtures/items");
    let entries: Vec<_> = fs::read_dir(&fixture_dir)
        .expect("read fixtures/items directory")
        .filter_map(Result::ok)
        .filter(|entry| entry.path().extension().and_then(|s| s.to_str()) == Some("txt"))
        .collect();

    assert!(
        entries.len() >= 8,
        "expected at least 8 item fixtures, found {}",
        entries.len()
    );

    for entry in entries {
        let path = entry.path();
        let raw = fs::read_to_string(&path).expect("read fixture text");
        let parsed = parse_item(&raw)
            .unwrap_or_else(|err| panic!("failed to parse fixture {}: {err}", path.display()));
        assert!(
            !parsed.item_class.is_empty(),
            "empty item_class for {path:?}"
        );
        assert!(!parsed.base_type.is_empty(), "empty base_type for {path:?}");
    }
}

#[test]
fn verifies_specific_fixture_contracts() {
    let base = Path::new(env!("CARGO_MANIFEST_DIR")).join("../fixtures/items");

    let divine =
        parse_item(&fs::read_to_string(base.join("currency_divine.txt")).unwrap()).unwrap();
    assert_eq!(divine.rarity, ItemRarity::Currency);
    assert_eq!(divine.base_type, "Divine Orb");
    assert_eq!(divine.stack_size, Some((3, 20)));
    assert!(divine.mods.is_empty());

    let normal = parse_item(&fs::read_to_string(base.join("normal_body.txt")).unwrap()).unwrap();
    assert_eq!(normal.rarity, ItemRarity::Normal);
    assert_eq!(normal.quality, Some(20));
    assert_eq!(normal.sockets, 2);
    assert_eq!(normal.item_level, Some(81));
    assert_eq!(
        normal.defense_stats.as_ref().and_then(|d| d.energy_shield),
        Some(312)
    );

    let magic = parse_item(&fs::read_to_string(base.join("magic_amulet.txt")).unwrap()).unwrap();
    assert_eq!(magic.rarity, ItemRarity::Magic);
    assert!(magic.mods.iter().any(|m| m.kind == ModKind::Implicit));
    let magic_affix = magic.affix_summary.expect("magic affix summary");
    assert_eq!(magic_affix.prefixes_max, 1);
    assert_eq!(magic_affix.suffixes_max, 1);
    assert!(magic_affix.is_estimated);

    let unique = parse_item(&fs::read_to_string(base.join("unique_body.txt")).unwrap()).unwrap();
    assert_eq!(unique.rarity, ItemRarity::Unique);
    assert_eq!(unique.name.as_deref(), Some("Ghostwrithe"));
    assert!(unique.mods.iter().any(|m| m.kind == ModKind::Rune));
    assert!(
        !unique
            .mods
            .iter()
            .any(|m| m.raw_text.contains("Only those who embrace")),
        "flavor text must be excluded from mods"
    );

    let xbow = parse_item(&fs::read_to_string(base.join("rare_crossbow.txt")).unwrap()).unwrap();
    assert_eq!(xbow.rarity, ItemRarity::Rare);
    assert!(!xbow.advanced_data_present);
    let dps = xbow.weapon_stats.expect("crossbow weapon stats");
    assert!((dps.total_dps - 353.1).abs() < 0.05);
    assert!(xbow.affix_summary.expect("crossbow affixes").is_estimated);

    let ring =
        parse_item(&fs::read_to_string(base.join("rare_ring_advanced.txt")).unwrap()).unwrap();
    assert_eq!(ring.rarity, ItemRarity::Rare);
    assert!(ring.advanced_data_present);
    let ring_affix = ring.affix_summary.expect("ring affix summary");
    assert_eq!(ring_affix.prefixes_used, 2);
    assert_eq!(ring_affix.suffixes_used, 3);
    assert!(!ring_affix.is_estimated);
    assert!(ring.mods.iter().any(|m| m.kind == ModKind::Desecrated));
    assert!(ring
        .mods
        .iter()
        .any(|m| m.normalized_template == "+# to maximum Life" && m.tier == Some(1)));

    let gem = parse_item(&fs::read_to_string(base.join("gem_spark.txt")).unwrap()).unwrap();
    assert_eq!(gem.rarity, ItemRarity::Gem);
    assert_eq!(gem.base_type, "Spark");
    assert_eq!(gem.sockets, 3);

    let waystone = parse_item(&fs::read_to_string(base.join("waystone_t15.txt")).unwrap()).unwrap();
    assert_eq!(waystone.rarity, ItemRarity::Waystone);
    assert!(waystone.corrupted);
    assert_eq!(waystone.item_level, Some(81));
    assert!(!waystone.mods.is_empty());
}
