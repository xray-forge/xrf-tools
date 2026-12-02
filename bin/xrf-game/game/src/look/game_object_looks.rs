use std::collections::HashMap;
use std::sync::Arc;

use xrf_game_config::ConfigSource;
use xrf_game_objects::{ObjectId, ObjectRecord, ObjectRegistry};
use xrf_level_source::{LevelSpawnCategory, LevelSpawnRelease};
use xrf_ltx::Ltx;
use xrf_math::glam::Vec3;
use xrf_spawn::{AlifeClass, AlifeObject, SpawnPlacedObjects};

use crate::host::game_configs::GameConfigs;
use crate::look::game_object_look::GameObjectLook;
use crate::look::game_rest_poses::GameRestPoses;
use crate::look::spawn_id_index::SpawnIdIndex;

/// Presentation's look table by object id, built at a new game from spawn packets and, once start squads exist, from
/// created creatures' sections and traders' characters. It never changes afterwards and never reaches game state;
/// objects without a look are drawn as nothing.
#[derive(Debug, Default)]
pub struct GameObjectLooks {
  /// Looks by id slot, each keeping its id.
  looks: Vec<Option<GameObjectLook>>,
}

impl GameObjectLooks {
  /// Creates a table of `looks`.
  pub fn new(looks: impl IntoIterator<Item = GameObjectLook>) -> Self {
    Self::default().extended(looks)
  }

  /// Returns the table with `looks` added, replacing any in their slots.
  #[must_use]
  pub fn extended(mut self, looks: impl IntoIterator<Item = GameObjectLook>) -> Self {
    for look in looks {
      let slot: usize = look.id.get_index() as usize;

      if self.looks.len() <= slot {
        self.looks.resize_with(slot + 1, || None);
      }

      self.looks[slot] = Some(look);
    }

    self
  }

  /// Creates looks for spawn-placed registry objects, found by their records' spawn ids, by level viewer rules: visual,
  /// category, release marks from new-game releases, and hidden-until-detected artefacts per `system.ltx`. Creatures
  /// rest in their class cycle from `poses`.
  pub(crate) fn of_spawn(
    placed: &SpawnPlacedObjects,
    objects: &ObjectRegistry,
    configs: &GameConfigs,
    poses: &GameRestPoses,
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
    let looks: Vec<GameObjectLook> = objects
      .get_records()
      .iter()
      .filter_map(|(id, record)| {
        let object: &AlifeObject = packets.find(record.spawn_id)?;
        let (category, visual) = LevelSpawnCategory::get_drawn_visual(object)?;

        Some(GameObjectLook {
          id,
          visual: Arc::clone(visuals.entry(visual).or_insert_with(|| Arc::from(visual))),
          pose: poses.get(&AlifeClass::from_cls_id(&record.class)),
          group: Some(category.get_group(object, LevelSpawnRelease::find(&released, object), Some(sections))),
          offset: Vec3::ZERO,
        })
      })
      .collect();

    Self::new(looks)
  }

  /// Returns `id`'s look; `None` when drawn as nothing.
  pub fn get(&self, id: ObjectId) -> Option<&GameObjectLook> {
    self
      .looks
      .get(id.get_index() as usize)?
      .as_ref()
      .filter(|look| look.id == id)
  }

  /// Returns the number of looks.
  pub fn count(&self) -> usize {
    self.looks.iter().flatten().count()
  }
}
