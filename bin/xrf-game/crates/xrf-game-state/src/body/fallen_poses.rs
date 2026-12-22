use std::sync::Arc;

use xrf_collections::BTreeMap;
use xrf_game_movement::Knockdown;
use xrf_game_objects::{ObjectId, ObjectRegistry};
use xrf_game_world::{Persistent, Store};
use xrf_math::glam::Mat4;

use crate::body::creature_poser::CreaturePoser;

/// The bones of a creature off its feet and the tick its row last changed on as they were posed.
#[derive(Debug)]
struct FallenPose {
  changed: u64,
  bones: Arc<[Mat4]>,
}

/// The bones of every creature off its feet at the end of the last tick, each kept while its row stands unchanged, so
/// a field of the dead costs a tick nothing. What a row and its motion give, never saved: a reader that finds none
/// poses the body itself.
#[derive(Debug, Default)]
pub(crate) struct FallenPoses {
  poses: BTreeMap<ObjectId, FallenPose>,
}

impl FallenPoses {
  /// Returns the bones of creature `id`, whose row last changed on tick `changed`.
  pub(crate) fn find(&self, id: ObjectId, changed: Option<u64>) -> Option<&Arc<[Mat4]>> {
    self
      .poses
      .get(&id)
      .filter(|pose| Some(pose.changed) == changed)
      .map(|pose| &pose.bones)
  }

  /// Poses by `poser` every online creature of `knockdowns` that moved since the last tick, and forgets those no longer
  /// down.
  pub(crate) fn refresh(
    &mut self,
    poser: CreaturePoser<'_>,
    objects: &ObjectRegistry,
    knockdowns: &Store<Knockdown, Persistent>,
  ) {
    self
      .poses
      .retain(|id, _| knockdowns.contains(*id) && objects.is_online(*id));

    for (id, down) in knockdowns.iter().filter(|(id, _)| objects.is_online(*id)) {
      let changed: Option<u64> = knockdowns.get_changed_tick(id);

      // One that gets up moves by the clock, its row unchanged.
      if !down.is_rising() && self.find(id, changed).is_some() {
        continue;
      }

      if let (Some(changed), Some(bones)) = (changed, poser.find_bones(objects, id, Some(down))) {
        self.poses.insert(
          id,
          FallenPose {
            changed,
            bones: Arc::from(bones),
          },
        );
      }
    }
  }

  pub(crate) fn clear(&mut self) {
    self.poses.clear();
  }
}
