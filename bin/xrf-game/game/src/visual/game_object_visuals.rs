use std::collections::HashMap;
use std::sync::Arc;

use xrf_game_config::ConfigSource;
use xrf_game_navigation::{LocomotionConfig, LocomotionSettings};
use xrf_game_objects::{ObjectId, ObjectRecord, ObjectRegistry};
use xrf_level_source::{LevelSpawnCategory, LevelSpawnRelease};
use xrf_ltx::Ltx;
use xrf_math::glam::Vec3;
use xrf_spawn::{AlifeClass, AlifeObject, SpawnPlacedObjects};
use xrf_world::WorldObjectMobility;

use crate::host::game_configs::GameConfigs;
use crate::visual::game_creature_gait::GameCreatureGait;
use crate::visual::game_creature_kind::GameCreatureKind;
use crate::visual::game_idle_poses::GameIdlePoses;
use crate::visual::game_object_visual::GameObjectVisual;
use crate::visual::spawn_id_index::SpawnIdIndex;

/// Presentation's object visual table by object id, built at a new game from spawn packets and, once start squads
/// exist, from created creatures' sections and traders' characters. It never changes afterwards and never reaches game
/// state; objects without one are drawn as nothing.
#[derive(Debug, Default)]
pub struct GameObjectVisuals {
  /// Object visuals by id slot, each keeping its id.
  object_visuals: Vec<Option<GameObjectVisual>>,
}

impl GameObjectVisuals {
  /// Creates a table of `object_visuals`.
  pub fn new(object_visuals: impl IntoIterator<Item = GameObjectVisual>) -> Self {
    Self::default().extended(object_visuals)
  }

  /// Returns the table with `object_visuals` added, replacing any in their slots.
  #[must_use]
  pub fn extended(mut self, object_visuals: impl IntoIterator<Item = GameObjectVisual>) -> Self {
    for object_visual in object_visuals {
      let slot: usize = object_visual.id.get_index() as usize;

      if self.object_visuals.len() <= slot {
        self.object_visuals.resize_with(slot + 1, || None);
      }

      self.object_visuals[slot] = Some(object_visual);
    }

    self
  }

  /// Creates object visuals for spawn-placed registry objects, found by their records' spawn ids, by level viewer
  /// rules: visual, category, release marks from new-game releases, and hidden-until-detected artefacts per
  /// `system.ltx`. Creatures idle in their class cycle from `poses` and stand movable.
  pub(crate) fn of_spawn(
    placed: &SpawnPlacedObjects,
    objects: &ObjectRegistry,
    configs: &GameConfigs,
    poses: &GameIdlePoses,
  ) -> Self {
    let released: HashMap<String, LevelSpawnRelease> = configs.read_new_game_releases();
    let sections: &Ltx = configs.get_system().get_ltx();
    let packets: SpawnIdIndex<&AlifeObject> =
      SpawnIdIndex::new(placed.objects.iter().map(|placed| &placed.object), |object| {
        object.header.spawn_id
      });

    if packets.count_unkeyed() > 0 {
      log::warn!(
        "{} spawn objects carry spawn id {}, which marks an object created during play, and are drawn as nothing",
        packets.count_unkeyed(),
        ObjectRecord::NO_SPAWN_ID
      );
    }

    let mut visuals: HashMap<&str, Arc<str>> = HashMap::new();
    let object_visuals: Vec<GameObjectVisual> = objects
      .get_records()
      .iter()
      .filter_map(|(id, record)| {
        let object: &AlifeObject = packets.find(record.spawn_id)?;
        let (category, visual) = LevelSpawnCategory::get_drawn_visual(object)?;

        Some(GameObjectVisual {
          id,
          visual: Arc::clone(visuals.entry(visual).or_insert_with(|| Arc::from(visual))),
          pose: poses.get(&AlifeClass::from_cls_id(&record.class)),
          group: Some(category.get_group(object, LevelSpawnRelease::find(&released, object), Some(sections))),
          offset: Vec3::ZERO,
          mobility: Self::get_mobility(objects, id),
          gait: None,
        })
      })
      .collect();

    Self::new(object_visuals)
  }

  /// Returns the table with each creature whose section walks in `locomotion` animated by its gait: stalkers and
  /// monsters, by their server class in `objects`.
  #[must_use]
  pub(crate) fn walked(mut self, objects: &ObjectRegistry, locomotion: &LocomotionConfig) -> Self {
    for object_visual in self.object_visuals.iter_mut().flatten() {
      let Some(record) = objects.get_records().get(object_visual.id) else {
        continue;
      };
      let kind: GameCreatureKind = match AlifeClass::from_cls_id(&record.class) {
        AlifeClass::SeStalker | AlifeClass::ClearSkySeStalker => GameCreatureKind::Stalker,
        AlifeClass::SeMonster | AlifeClass::ClearSkySeMonster => GameCreatureKind::Monster,
        _ => continue,
      };

      object_visual.gait = locomotion
        .get(&record.section)
        .map(|settings: &LocomotionSettings| GameCreatureGait {
          kind,
          walk_speed: settings.max_walk_speed,
          run_speed: settings.max_run_speed,
        });
    }

    self
  }

  /// Returns the mobility `id` stands with: `Movable` for a creature, which may walk, `Static` for anything else.
  pub(crate) fn get_mobility(objects: &ObjectRegistry, id: ObjectId) -> WorldObjectMobility {
    if objects.get_creatures().contains(id) {
      WorldObjectMobility::Movable
    } else {
      WorldObjectMobility::Static
    }
  }

  /// Returns `id`'s object visual; `None` when drawn as nothing.
  pub fn get(&self, id: ObjectId) -> Option<&GameObjectVisual> {
    self
      .object_visuals
      .get(id.get_index() as usize)?
      .as_ref()
      .filter(|object_visual| object_visual.id == id)
  }

  /// Returns the number of object visuals.
  pub fn count(&self) -> usize {
    self.object_visuals.iter().flatten().count()
  }
}
