//! Reads `drop_manager.ltx`'s sections by their roles, and a level's counts from the difficulty's by its multipliers.

use xrf_game_config::{ConfigFile, ConfigIssues};
use xrf_game_contract::Difficulty;

use crate::loot::death_drop::DeathDrop;
use crate::loot::death_loot_config::DeathLootConfig;
use crate::loot::drop_count::DropCount;
use crate::tests::fixtures::config;

/// A drop of `section` at `chance`.
fn drop(section: &str, chance: f32) -> DeathDrop {
  DeathDrop {
    section: String::from(section),
    chance,
  }
}

#[test]
fn reads_kept_items_ammo_dependencies_and_a_communitys_drops_in_key_order_inherited_lines_included() {
  let config: DeathLootConfig = config();

  assert!(config.is_kept("device_pda_quest"));
  assert!(!config.is_kept("device_pda"));
  assert!(config.is_ammo("ammo_9x18_fmj") && !config.is_ammo("medkit"));
  assert_eq!(
    config.get_dependencies("ammo_9x18_fmj"),
    Some(&[String::from("wpn_pm")][..])
  );
  assert_eq!(config.get_dependencies("medkit"), None);
  assert_eq!(
    config.get_drops("bandit"),
    [
      drop("ammo_5.45x39_fmj", 1.0),
      drop("ammo_9x18_fmj", 1.0),
      drop("bandage", 0.5),
      drop("medkit", 1.0)
    ]
  );
  assert!(config.get_drops("monolith").is_empty());
  assert_eq!(config.count_kept(), 2);
  assert_eq!(config.count_sections(), 4);
  assert_eq!(config.count_difficulties(), 2);
}

#[test]
fn counts_a_drop_by_its_levels_multiplier_the_defaults_for_a_level_naming_none_and_none_for_one_left_out() {
  let config: DeathLootConfig = config();

  assert_eq!(
    config.find_count(Difficulty::Stalker, "zaton", "bandage"),
    Some(DropCount { min: 1.0, max: 3.0 }),
    "inherited counts and multipliers"
  );
  assert_eq!(
    config.find_count(Difficulty::Novice, "zaton", "medkit"),
    Some(DropCount { min: 0.0, max: 0.0 })
  );
  assert_eq!(
    config.find_count(Difficulty::Novice, "jupiter", "medkit"),
    Some(DropCount { min: 1.0, max: 1.0 })
  );
  assert_eq!(
    config.find_count(Difficulty::Veteran, "zaton", "medkit"),
    None,
    "no veteran counts"
  );
  assert_eq!(config.find_count(Difficulty::Novice, "zaton", "af_medusa"), None);
}

#[test]
fn refuses_a_count_that_is_neither_one_number_nor_two() {
  let file: ConfigFile = ConfigFile::parse("drop_manager.ltx", "[item_count_0]\nmedkit = 1, 2, 3\nbandage = 2\n")
    .expect("the drop config parses");
  let mut issues: ConfigIssues = ConfigIssues::default();
  let config: DeathLootConfig = DeathLootConfig::read(&file, &mut issues);

  assert_eq!(issues.len(), 1);
  assert_eq!(config.find_count(Difficulty::Novice, "default", "medkit"), None);
}
