//! Sections of `drop_manager.ltx`.

use xrf_game_objects::EntityName;

use crate::loot::death_drop::DeathDrop;
use crate::loot::death_loot_config::DeathLootConfig;
use crate::tests::fixtures::config;

fn drop(entity: &str, chance: f32) -> DeathDrop {
  DeathDrop {
    entity: EntityName::new(entity),
    chance,
  }
}

#[test]
fn reads_kept_items_ammo_dependencies_and_a_communitys_drops_in_key_order_inherited_lines_included() {
  let config: DeathLootConfig = config();

  assert!(config.is_kept(&EntityName::new("device_pda_quest")));
  assert!(!config.is_kept(&EntityName::new("device_pda")));
  assert!(config.is_ammo(&EntityName::new("ammo_9x18_fmj")) && !config.is_ammo(&EntityName::new("medkit")));
  assert_eq!(
    config.get_dependencies(&EntityName::new("ammo_9x18_fmj")),
    Some(&[EntityName::new("wpn_pm")][..])
  );
  assert_eq!(config.get_dependencies(&EntityName::new("medkit")), None);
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
}

#[test]
fn multiplies_by_the_level_the_defaults_for_a_level_without_a_section_and_nothing_for_an_item_left_out() {
  let config: DeathLootConfig = config();
  let multiply = |level: &str, entity: &str| -> f32 { config.get_multiplier(level, &EntityName::new(entity)) };

  assert_eq!(multiply("shore", "medkit"), 0.0);
  assert_eq!(multiply("shore", "bandage"), 1.0, "inherited");
  assert_eq!(multiply("hilltop", "medkit"), 1.0);
  assert_eq!(multiply("shore", "af_medusa"), 0.0);
}
