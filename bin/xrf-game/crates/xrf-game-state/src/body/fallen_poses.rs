use std::sync::Arc;

use xrf_collections::BTreeMap;
use xrf_game_movement::Knockdown;
use xrf_game_objects::{ObjectId, ObjectRegistry};
use xrf_game_world::{Persistent, Store};
use xrf_math::glam::Mat4;

use crate::body::creature_poser::CreaturePoser;

/// Bones of a knocked-down creature, and the last change tick of the row they were posed from.
#[derive(Debug)]
struct FallenPose {
  changed: u64,
  bones: Arc<[Mat4]>,
}

/// Bones of every knocked-down creature at the end of the last tick, reused while its row is unchanged, so resting
/// bodies cost a tick nothing.
///
/// The cache is not saved; a reader that finds no entry poses the body itself.
#[derive(Debug, Default)]
pub(crate) struct FallenPoses {
  poses: BTreeMap<ObjectId, FallenPose>,
}

impl FallenPoses {
  /// Returns the bones of creature `id` if they were posed from the row changed on tick `changed`.
  pub(crate) fn find(&self, id: ObjectId, changed: Option<u64>) -> Option<&Arc<[Mat4]>> {
    self
      .poses
      .get(&id)
      .filter(|pose| Some(pose.changed) == changed)
      .map(|pose| &pose.bones)
  }

  /// Poses every online creature of `knockdowns` whose row changed, and drops those no longer down.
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

      // A rising creature moves with time while its row is unchanged.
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
