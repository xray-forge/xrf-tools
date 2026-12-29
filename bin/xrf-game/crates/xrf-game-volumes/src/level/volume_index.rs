use std::sync::Arc;

use xrf_game_objects::{ObjectId, ObjectRegistry, PlacementKey};
use xrf_math::glam::Vec3;

use crate::level::level_volume::LevelVolume;
use crate::level::level_volumes::LevelVolumes;

/// Volumes of the played level with the objects they belong to.
///
/// Those are found in the registry at the first step, as a save may hold a placed object under another id.
#[derive(Clone, Debug, Default)]
pub struct VolumeIndex {
  volumes: LevelVolumes,
  /// Object of each volume by its index, `None` for one the game does not have. Empty until the first step.
  objects: Option<Vec<Option<ObjectId>>>,
}

impl VolumeIndex {
  pub fn new(volumes: Vec<LevelVolume>) -> Self {
    Self {
      volumes: LevelVolumes::new(volumes),
      objects: None,
    }
  }

  /// Returns every volume of the level, shared because they never change on one.
  pub fn get_volumes(&self) -> &Arc<[LevelVolume]> {
    self.volumes.get_volumes()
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

    self.objects = Some(
      self
        .volumes
        .get_volumes()
        .iter()
        .map(|volume| registry.find_by_placement(volume.placement.as_str()))
        .collect(),
    );
  }

  /// Returns the objects whose volume `point` is inside of, those that `registry` still has, each with its placement.
  pub(crate) fn list_at(
    &self,
    registry: &ObjectRegistry,
    point: Vec3,
  ) -> impl Iterator<Item = (ObjectId, &PlacementKey)> {
    self.volumes.list_at(point).filter_map(|index| {
      let object: ObjectId = (*self.objects.as_ref()?.get(index)?)?;

      registry
        .get_records()
        .contains(object)
        .then(|| (object, &self.volumes.get_volumes()[index].placement))
    })
  }
}
