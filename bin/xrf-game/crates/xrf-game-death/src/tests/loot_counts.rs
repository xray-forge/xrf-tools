//! Counts of what the dead drop, and what is refused of them.

use xrf_game_objects::EntityName;

use crate::loot::drop_count::DropCount;
use crate::loot::loot_counts_definitions::LootCountsDefinitions;
use crate::tests::fixtures::{LOOT_COUNTS, read_loot_counts};

#[test]
fn counts_what_a_table_leaves_out_as_the_default_one_does() {
  let (counts, issues) = read_loot_counts(LOOT_COUNTS);
  let find = |name: &str, item: &str| -> Option<(f32, f32)> {
    counts
      .find(name, &EntityName::new(item))
      .map(|DropCount { min, max }| (min, max))
  };

  assert_eq!(issues, [""; 0]);
  assert_eq!(counts.count(), 2);
  assert!(counts.has_default());
  assert_eq!(find("default", "medkit"), Some((1.0, 1.0)));
  assert_eq!(find("scarce", "medkit"), Some((0.0, 1.0)));
  assert_eq!(find("scarce", "ammo_5.45x39_fmj"), Some((10.0, 30.0)));
  assert_eq!(find("undeclared", "bandage"), Some((1.0, 3.0)));
  assert_eq!(find("scarce", "af_medusa"), None);
}

#[test]
fn counts_only_what_a_table_lists_without_a_default_one() {
  let (counts, _): (LootCountsDefinitions, Vec<String>) =
    read_loot_counts("[loot_counts.scarce]\ncounts.medkit.min = 1\n");

  assert!(!counts.has_default());
  assert!(counts.find("scarce", &EntityName::new("medkit")).is_some());
  assert!(counts.find("scarce", &EntityName::new("bandage")).is_none());
}

#[test]
fn refuses_to_count_what_is_no_item_or_down_from_its_least() {
  let (_, issues) =
    read_loot_counts("[loot_counts.default]\ncounts.medkti.min = 1\ncounts.bandage = { min = 3, max = 1 }\n");

  assert_eq!(
    issues,
    [
      "loot_counts.ltx:2: failure: [loot_counts.default] counts.medkti: counts an entity that is no item; did you mean \
       'medkit'?",
      "loot_counts.ltx:3: failure: [loot_counts.default] counts.bandage.max: is 1, below the least count, 3",
    ]
  );
}
