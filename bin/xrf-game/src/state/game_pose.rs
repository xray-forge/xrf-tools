use std::f32::consts::{PI, TAU};
use std::sync::Arc;

use xrf_game_animation::{CreatureKind, CreatureMotion};
use xrf_game_loop::LoopBlend;
use xrf_game_objects::ObjectId;
use xrf_math::glam::Vec3;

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
  /// Teleport count (`ObjectRegistry::get_teleports`); a change between two frames means the object was placed, not
  /// moved.
  pub teleports: u64,
  /// Whether it is an inventory item one may take (`can_take`), which the use key picks among free-standing objects.
  pub is_takeable: bool,
  /// The cycle a walking creature plays; `None` for anything else.
  pub motion: Option<CreatureMotion>,
  /// The model a creature wears (`ObjectRegistry::get_visuals`), the one its body is hit in, so it is drawn as it is
  /// hit; `None` for anything but a creature.
  pub visual: Option<Arc<str>>,
  /// Which body a stalker or monster animates, by its server class; `None` for anything else.
  pub kind: Option<CreatureKind>,
}

impl GamePose {
  /// Returns whether the object moved here from `previous` over the tick, so it may be drawn in between; false after a
  /// teleport.
  pub fn is_moved_on_from(&self, previous: &Self) -> bool {
    self.teleports == previous.teleports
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
