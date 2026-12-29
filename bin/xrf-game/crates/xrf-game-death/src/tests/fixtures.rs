use std::sync::Arc;

use xray_spawn::ClsId;
use xrf_game_config::{ConfigFile, ConfigIssues};
use xrf_game_contract::{ItemType, ItemTypes};
use xrf_game_graph::{GraphVertexId, LevelId};
use xrf_game_objects::{ObjectId, ObjectRecord, ObjectRegistry, ObjectSwitching};
use xrf_ltx::{Ltx, LtxResolution};
use xrf_math::glam::Vec3;

use crate::loot::death_loot_config::DeathLootConfig;

/// Short `drop_manager.ltx` in xrf-engine's shape.
///
/// It has a kept PDA and rifle, two ammo sections that each depend on a weapon, and a stalker community whose drops the
/// bandit one inherits. It also has multipliers for Shore and the default level, and counts for the novice and stalker
/// difficulties.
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

[shore]:default
medkit = 0

[stalker]
ammo_5.45x39_fmj = 1
ammo_9x18_fmj = 1
medkit = 1
bandage = 0

[bandit]:stalker
bandage = 0.5
";

/// Returns the types of the items that the tests put on a body.
pub(crate) fn item_types() -> ItemTypes {
  ItemTypes::new(
    [
      ("wpn_ak74", ItemType::Firearm),
      ("wpn_ak74_quest", ItemType::Firearm),
      ("ammo_5.45x39_fmj", ItemType::Ammo),
      ("device_pda", ItemType::Miscellaneous),
      ("device_pda_quest", ItemType::Miscellaneous),
      ("wpn_binoc", ItemType::Binoculars),
      ("bolt", ItemType::Bolt),
      ("medkit", ItemType::Consumable),
      ("af_medusa", ItemType::Artefact),
      ("grenade_f1", ItemType::Grenade),
    ]
    .map(|(section, r#type)| (String::from(section), r#type)),
  )
}

/// Returns the config of `DROP_MANAGER` with the parents of its sections resolved, as in the tree's configs. Panics on
/// any issue.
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

/// Creates an object of `section` and `class` at the origin, held by `holder` if given.
pub(crate) fn create(objects: &mut ObjectRegistry, section: &str, class: ClsId, holder: Option<ObjectId>) -> ObjectId {
  let id: ObjectId = objects
    .create(
      ObjectRecord {
        section: String::from(section),
        name: String::from(section),
        class,
        position: Vec3::ZERO,
        direction: Vec3::Z,
        game_vertex: Some(GraphVertexId::of_index(1)),
        placement: None,
        story_id: None,
        switching: ObjectSwitching::ByDistance,
      },
      Some(LevelId::new(0, "shore")),
    )
    .expect("the object is created");

  if holder.is_some() {
    objects.transfer(id, holder, 0);
  }

  id
}
