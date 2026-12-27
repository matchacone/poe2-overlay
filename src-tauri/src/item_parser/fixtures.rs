use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct DemoFixture {
    pub id: String,
    pub label: String,
    pub category: String,
    pub raw_text: String,
}

const FIXTURES: [(&str, &str, &str, &str); 8] = [
    (
        "currency_divine",
        "Divine Orb",
        "Currency",
        include_str!("../../../fixtures/items/currency_divine.txt"),
    ),
    (
        "normal_body",
        "Expert Hexer's Robe",
        "Normal",
        include_str!("../../../fixtures/items/normal_body.txt"),
    ),
    (
        "magic_amulet",
        "Solar Amulet of the Fox",
        "Magic",
        include_str!("../../../fixtures/items/magic_amulet.txt"),
    ),
    (
        "unique_body",
        "Ghostwrithe",
        "Unique",
        include_str!("../../../fixtures/items/unique_body.txt"),
    ),
    (
        "rare_crossbow",
        "Blight Volley (Plain Ctrl+C)",
        "Rare",
        include_str!("../../../fixtures/items/rare_crossbow.txt"),
    ),
    (
        "rare_ring_advanced",
        "Gale Coil (Ctrl+Alt+C)",
        "Rare",
        include_str!("../../../fixtures/items/rare_ring_advanced.txt"),
    ),
    (
        "gem_spark",
        "Spark (Lv 19)",
        "Gem",
        include_str!("../../../fixtures/items/gem_spark.txt"),
    ),
    (
        "waystone_t15",
        "Dread Passage (T15)",
        "Waystone",
        include_str!("../../../fixtures/items/waystone_t15.txt"),
    ),
];

pub fn list_demo_fixtures() -> Vec<DemoFixture> {
    FIXTURES
        .iter()
        .map(|(id, label, category, raw_text)| DemoFixture {
            id: (*id).to_string(),
            label: (*label).to_string(),
            category: (*category).to_string(),
            raw_text: (*raw_text).to_string(),
        })
        .collect()
}

pub fn find_demo_fixture(id: &str) -> Option<DemoFixture> {
    FIXTURES
        .iter()
        .find(|(fixture_id, ..)| *fixture_id == id)
        .map(|(fixture_id, label, category, raw_text)| DemoFixture {
            id: (*fixture_id).to_string(),
            label: (*label).to_string(),
            category: (*category).to_string(),
            raw_text: (*raw_text).to_string(),
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lists_all_eight_embedded_fixtures_and_finds_by_id() {
        let fixtures = list_demo_fixtures();
        assert_eq!(fixtures.len(), 8);
        assert!(find_demo_fixture("rare_ring_advanced").is_some());
        assert!(find_demo_fixture("missing_fixture").is_none());
    }
}
