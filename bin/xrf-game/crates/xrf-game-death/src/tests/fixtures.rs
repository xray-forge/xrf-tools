use std::sync::Arc;

use xrf_game_config::{ConfigFile, ConfigIssues};
use xrf_game_objects::{ObjectId, ObjectRecord, ObjectRegistry, ObjectSwitching};
use xrf_ltx::{Ltx, LtxResolution};
use xrf_math::glam::Vec3;
use xrf_spawn::ClsId;

use crate::loot::death_loot_config::DeathLootConfig;

/// A `drop_manager.ltx` in xrf-engine's shape, cut down: a kept PDA and rifle, two ammo sections each depending on a weapon, a
/// stalker community inheriting nothing and a bandit one inheriting it, Zaton's multipliers and the default's, and the
/// novice's and stalker's counts.
pub(crate) const DROP_MANAGER: &str = "\
[item_dependence]
ammo_5.45x39_fmj = wpn_ak74
ammo_9x18_fmj = wpn_pm

[keep_items]
device_pda_quest
wpn_ak74_quest

[ammo_sections]
ammo_5.45x39_fmj
ammo_9x18_fmj

[item_count_0]
ammo_5.45x39_fmj = 10, 30
ammo_9x18_fmj = 12, 36
medkit = 1
bandage = 1, 3

[item_count_1]:item_count_0

[default]
ammo_5.45x39_fmj = 1
ammo_9x18_fmj = 1
medkit = 1
bandage = 1

[zaton]:default
medkit = 0

[stalker]
ammo_5.45x39_fmj = 1
ammo_9x18_fmj = 1
medkit = 1
bandage = 0

[bandit]:stalker
bandage = 0.5
";

/// The config `DROP_MANAGER` reads to with its sections' parents resolved, as the tree's configs are, refusing any
/// issue.
pub(crate) fn config() -> DeathLootConfig {
  let ltx: Ltx = Ltx::read_from_str(DROP_MANAGER)
    .and_then(Ltx::into_inherited)
    .expect("the drop config parses");
  let file: ConfigFile = ConfigFile::of_resolution("drop_manager.ltx", Arc::new(LtxResolution::new_plain(ltx)));
  let mut issues: ConfigIssues = ConfigIssues::default();
  let config: DeathLootConfig = DeathLootConfig::read(&file, &mut issues);

  assert!(issues.is_empty(), "{:?}", issues.iter().collect::<Vec<_>>());

  config
}

/// Creates an object of `section` and `class` at the origin, held by `holder` when given.
pub(crate) fn create(
  objects: &mut ObjectRegistry,
  (section, class): (&str, ClsId),
  holder: Option<ObjectId>,
) -> ObjectId {
  let id: ObjectId = objects
    .create(
      ObjectRecord {
        section: String::from(section),
        name: String::from(section),
        class,
        position: Vec3::ZERO,
        direction: Vec3::Z,
        game_vertex: Some(1),
        level_vertex: Some(2),
        story_id: None,
        spawn_id: ObjectRecord::NO_SPAWN_ID,
        switching: ObjectSwitching::ByDistance,
      },
      Some(0),
    )
    .expect("the object is created");

  if holder.is_some() {
    objects.transfer(id, holder, 0);
  }

  id
}
