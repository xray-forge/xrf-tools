use std::f32::consts::{PI, TAU};
use std::sync::Arc;

use xrf_game_animation::CreatureMotion;
use xrf_game_loop::LoopBlend;
use xrf_game_objects::{ObjectId, ObjectTeleports, TeleportKind};
use xrf_math::glam::{Mat4, Vec3};
use xrf_spawn::ClsId;

/// Online object pose after a tick, which presentation draws blended between two ticks.
#[derive(Clone, Debug, PartialEq)]
pub struct GamePose {
  pub id: ObjectId,
  /// Position in engine space.
  pub position: Vec3,
  /// Direction as the record holds it.
  pub direction: Vec3,
  /// Holder, a box or creature; `None` for a free-standing object.
  pub holder: Option<ObjectId>,
  /// Teleports and their cuts (`ObjectRegistry::get_teleports`); a change between two frames means the object was
  /// placed, not moved.
  pub teleports: ObjectTeleports,
  /// The cycle a walking creature plays; `None` for anything else.
  pub motion: Option<CreatureMotion>,
  /// The bones of a creature off its feet or getting up, by bone index in engine-space world terms, drawn in place of
  /// its motion; `None` for one its motion poses.
  pub bones: Option<Arc<[Mat4]>>,
  /// The model the object stands in (`ObjectRegistry::get_visuals`), the one presentation draws, a creature's the one
  /// its body is hit in, so it is drawn as it is hit; `None` for one wearing none.
  pub visual: Option<Arc<str>>,
  /// The record's class, which says which body a creature animates and how presentation stands the object.
  pub class: ClsId,
}

impl GamePose {
  /// Returns the strongest teleport of the object since `before`, its pose in an earlier frame of the same state;
  /// `None` when it only moved, so it may be drawn in between. A load between the frames is the caller's to tell
  /// (`LoopRead::is_restored`).
  pub fn find_teleport_since(&self, before: &Self) -> Option<TeleportKind> {
    self.teleports.find_kind_since(&before.teleports)
  }

  /// Returns the angle `alpha` of the way from `from` to `to` by the shorter way round.
  fn blend_angle(from: f32, to: f32, alpha: f32) -> f32 {
    from + ((to - from + PI).rem_euclid(TAU) - PI) * alpha
  }
}

impl LoopBlend for GamePose {
  /// Lerps the position and turns each direction angle by the shorter way round, exactly the same while the object
  /// stands still; the rest is `next`'s.
  fn blend(&self, next: &Self, alpha: f32) -> Self {
    Self {
      position: self.position.lerp_monotonic(next.position, alpha),
      direction: Vec3::new(
        Self::blend_angle(self.direction.x, next.direction.x, alpha),
        Self::blend_angle(self.direction.y, next.direction.y, alpha),
        Self::blend_angle(self.direction.z, next.direction.z, alpha),
      ),
      ..next.clone()
    }
  }
}
