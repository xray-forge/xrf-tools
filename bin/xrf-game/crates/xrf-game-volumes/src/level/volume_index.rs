use std::sync::Arc;

use xray_spawn::SpawnId;
use xrf_collections::HashMap;
use xrf_game_objects::{ObjectId, ObjectRegistry};
use xrf_math::glam::Vec3;

use crate::level::level_volumes::LevelVolumes;

/// Volumes of the played level with the objects they belong to.
///
/// Those are found in the registry at the first step, as a save may hold a spawn entry under another id.
#[derive(Clone, Debug, Default)]
pub struct VolumeIndex {
  volumes: Arc<LevelVolumes>,
  /// Object of each volume by its index, `None` for one the game does not have. Empty until the first step.
  objects: Option<Vec<Option<ObjectId>>>,
}

impl VolumeIndex {
  pub fn new(volumes: Arc<LevelVolumes>) -> Self {
    Self { volumes, objects: None }
  }

  /// Forgets the objects, which a load replaces.
  pub fn forget_objects(&mut self) {
    self.objects = None;
  }

  /// Finds the object of each volume in `registry`, unless known.
  pub(crate) fn find_objects(&mut self, registry: &ObjectRegistry) {
    if self.objects.is_some() {
      return;
    }

    let spawned: HashMap<SpawnId, ObjectId> = if self.volumes.get_volumes().is_empty() {
      HashMap::new()
    } else {
      registry
        .get_records()
        .iter()
        .filter(|(_, record)| record.spawn_id != SpawnId::NONE)
        .map(|(id, record)| (record.spawn_id, id))
        .collect()
    };

    self.objects = Some(
      self
        .volumes
        .get_volumes()
        .iter()
        .map(|volume| spawned.get(&volume.spawn_id).copied())
        .collect(),
    );
  }

  /// Returns the objects whose volume `point` is inside of, those that `registry` still has.
  pub(crate) fn list_at(&self, registry: &ObjectRegistry, point: Vec3) -> impl Iterator<Item = ObjectId> {
    self.volumes.list_at(point).filter_map(|index| {
      let object: ObjectId = (*self.objects.as_ref()?.get(index)?)?;

      registry.get_records().contains(object).then_some(object)
    })
  }
}
