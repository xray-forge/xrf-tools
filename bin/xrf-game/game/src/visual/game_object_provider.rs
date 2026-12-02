use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Instant;

use xrf_game_loop::{LoopFrame, LoopSnapshots};
use xrf_math::Vector3d;
use xrf_math::glam::Mat4;
use xrf_visual::VisualTransform;
use xrf_world::{WorldHostObject, WorldObjectKey, WorldObjectMobility, WorldObjectProvider, WorldObjectRead};

use crate::state::game_frame::GameFrame;
use crate::state::game_pose::GamePose;
use crate::visual::game_object_visual::GameObjectVisual;
use crate::visual::game_object_visuals::GameObjectVisuals;

/// World provider of online A-Life objects from the latest loop frame: each unheld object with an object visual, keyed
/// by id and picked by slot. Its revision hashes drawn ids and places once per tick, so the world merges only when
/// objects switch, move, or are picked up or dropped. Objects stand where the latest tick left them, with no blending.
pub(crate) struct GameObjectProvider {
  snapshots: Arc<LoopSnapshots<GameFrame>>,
  object_visuals: Arc<GameObjectVisuals>,
  /// Tick of the last computed revision (`u64::MAX` before any) and that revision. Only the render thread reads the
  /// snapshots, so both are written together.
  seen_tick: AtomicU64,
  seen_revision: AtomicU64,
}

impl GameObjectProvider {
  /// FNV-1a 64-bit offset basis and prime.
  const HASH_START: u64 = 0xcbf2_9ce4_8422_2325;
  const HASH_PRIME: u64 = 0x0000_0100_0000_01b3;

  /// Creates a provider of online objects from `snapshots`, drawn as `object_visuals` says.
  pub(crate) fn new(snapshots: Arc<LoopSnapshots<GameFrame>>, object_visuals: Arc<GameObjectVisuals>) -> Self {
    Self {
      snapshots,
      object_visuals,
      seen_tick: AtomicU64::new(u64::MAX),
      seen_revision: AtomicU64::new(0),
    }
  }

  /// Returns the object visual `pose` is drawn with; `None` when held or drawn as nothing.
  fn get_drawn_look(&self, pose: &GamePose) -> Option<&GameObjectVisual> {
    if pose.holder.is_some() {
      return None;
    }

    self.object_visuals.get(pose.id)
  }

  /// Returns the revision at `latest`'s tick, computed once per tick and stable while nothing drawn changes.
  fn get_revision(&self, latest: &LoopFrame<GameFrame>) -> u64 {
    if self.seen_tick.load(Ordering::Relaxed) == latest.tick {
      return self.seen_revision.load(Ordering::Relaxed);
    }

    let revision: u64 = latest
      .state
      .poses
      .iter()
      .filter(|pose| self.get_drawn_look(pose).is_some())
      .fold(Self::HASH_START, |hash, pose| {
        [
          pose.id.get_raw(),
          u64::from(pose.position.x.to_bits()),
          u64::from(pose.position.y.to_bits()),
          u64::from(pose.position.z.to_bits()),
          u64::from(pose.direction.x.to_bits()),
          u64::from(pose.direction.y.to_bits()),
          u64::from(pose.direction.z.to_bits()),
        ]
        .into_iter()
        .fold(hash, |hash, word| (hash ^ word).wrapping_mul(Self::HASH_PRIME))
      });

    self.seen_revision.store(revision, Ordering::Relaxed);
    self.seen_tick.store(latest.tick, Ordering::Relaxed);

    revision
  }

  /// Returns the display transform from `pose` and `object_visual`'s offset: `CGameObject::net_Spawn`'s `XFORM` in
  /// renderer space.
  fn get_transform(pose: &GamePose, object_visual: &GameObjectVisual) -> Mat4 {
    Mat4::from_cols_array(
      &VisualTransform::of_spawn(
        &Vector3d::from(pose.position + object_visual.offset),
        &Vector3d::from(pose.direction),
      )
      .to_matrix(),
    )
  }
}

impl WorldObjectProvider for GameObjectProvider {
  /// Reads nothing before the first loop frame.
  fn read(&self, _: Instant, known: Option<u64>, objects: &mut Vec<WorldHostObject>) -> WorldObjectRead {
    let Some(latest) = self.snapshots.get_latest() else {
      return WorldObjectRead::Waiting;
    };
    let revision: u64 = self.get_revision(&latest);

    if known == Some(revision) {
      return WorldObjectRead::Unchanged;
    }

    objects.extend(latest.state.poses.iter().filter_map(|pose| {
      let object_visual: &GameObjectVisual = self.get_drawn_look(pose)?;

      Some(WorldHostObject {
        key: WorldObjectKey::new(pose.id.get_raw()),
        pick: pose.id.get_index(),
        visual: Arc::clone(&object_visual.visual),
        pose: object_visual.pose.clone(),
        transform: Self::get_transform(pose, object_visual),
        group: object_visual.group,
        mobility: WorldObjectMobility::Static,
      })
    }));
    // The poses are in id order, slot first; the world takes keys ascending by their raw value, generation first.
    objects.sort_unstable_by_key(|object| object.key);

    WorldObjectRead::Changed { revision }
  }
}
