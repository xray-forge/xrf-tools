use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Instant;

use xrf_game_loop::{LoopFeed, LoopFrame};
use xrf_math::Vector3d;
use xrf_math::glam::Mat4;
use xrf_visual::VisualTransform;
use xrf_world::{WorldFedObject, WorldObjectFeed, WorldObjectKey, WorldObjectMobility, WorldObjectRead};

use crate::look::game_object_look::GameObjectLook;
use crate::look::game_object_looks::GameObjectLooks;
use crate::state::game_frame::GameFrame;
use crate::state::game_pose::GamePose;

/// The objects A-Life brings online as the world stands them: from the loop's latest frame, each online object that
/// stands on its own (held ones are drawn with what holds them) and has a look, keyed by its id, picked by its slot.
///
/// Its revision is what stands, not the tick: a hash of every drawn object's id and place, worked out once a new tick,
/// so the world merges only when an object goes online or offline, moves, or is picked up or put down. Objects stand
/// where the latest tick left them; none moves while online yet, so nothing blends between ticks.
pub(crate) struct GameObjectFeed {
  feed: Arc<LoopFeed<GameFrame>>,
  looks: Arc<GameObjectLooks>,
  /// The tick whose revision was last worked out, `u64::MAX` before any, and that revision. The world reads a feed on
  /// one thread at a time, the render thread's, so the two are never written apart.
  seen_tick: AtomicU64,
  seen_revision: AtomicU64,
}

impl GameObjectFeed {
  /// FNV-1a's offset basis and prime, over 64 bits.
  const HASH_START: u64 = 0xcbf2_9ce4_8422_2325;
  const HASH_PRIME: u64 = 0x0000_0100_0000_01b3;

  /// A feed of the objects `feed`'s frames hold online, drawn as `looks` says.
  pub(crate) fn new(feed: Arc<LoopFeed<GameFrame>>, looks: Arc<GameObjectLooks>) -> Self {
    Self {
      feed,
      looks,
      seen_tick: AtomicU64::new(u64::MAX),
      seen_revision: AtomicU64::new(0),
    }
  }

  /// The look `pose` stands drawn with, none for an object that is held or drawn as nothing.
  fn get_drawn_look(&self, pose: &GamePose) -> Option<&GameObjectLook> {
    if pose.holder.is_some() {
      return None;
    }

    self.looks.get(pose.id)
  }

  /// What stands at `latest`'s tick, as a revision: worked out once a tick, the same while nothing drawn changes.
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

  /// Where an object is drawn as `pose` places it and `look` sets it off, for display alone:
  /// `CGameObject::net_Spawn`'s `XFORM`, in renderer space.
  fn get_transform(pose: &GamePose, look: &GameObjectLook) -> Mat4 {
    Mat4::from_cols_array(
      &VisualTransform::of_spawn(
        &Vector3d::from(pose.position + look.offset),
        &Vector3d::from(pose.direction),
      )
      .to_matrix(),
    )
  }
}

impl WorldObjectFeed for GameObjectFeed {
  /// Before the loop's first frame, nothing to stand yet.
  fn read(&self, _: Instant, known: Option<u64>, objects: &mut Vec<WorldFedObject>) -> WorldObjectRead {
    let Some(latest) = self.feed.get_latest() else {
      return WorldObjectRead::Waiting;
    };
    let revision: u64 = self.get_revision(&latest);

    if known == Some(revision) {
      return WorldObjectRead::Unchanged;
    }

    objects.extend(latest.state.poses.iter().filter_map(|pose| {
      let look: &GameObjectLook = self.get_drawn_look(pose)?;

      Some(WorldFedObject {
        key: WorldObjectKey::new(pose.id.get_raw()),
        pick: pose.id.get_index(),
        visual: Arc::clone(&look.visual),
        pose: look.pose.clone(),
        transform: Self::get_transform(pose, look),
        group: look.group,
        mobility: WorldObjectMobility::Static,
      })
    }));
    // The poses are in id order, slot first; the world takes keys ascending by their raw value, generation first.
    objects.sort_unstable_by_key(|object| object.key);

    WorldObjectRead::Changed { revision }
  }
}
