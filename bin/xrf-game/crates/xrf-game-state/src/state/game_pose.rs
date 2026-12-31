use std::f32::consts::{PI, TAU};
use std::sync::Arc;

use xrf_game_animation::CreatureMotion;
use xrf_game_contract::CreatureType;
use xrf_game_inventory::ItemAppearance;
use xrf_game_loop::LoopBlend;
use xrf_game_objects::{ObjectId, ObjectPlace, ObjectTeleports, TeleportKind};
use xrf_math::glam::{Mat4, Vec3};
use xrf_visual::ObjectLight;

/// Pose of an online object after a tick, which presentation interpolates between two ticks.
#[derive(Clone, Debug, PartialEq)]
pub struct GamePose {
  pub id: ObjectId,
  /// Position in engine space.
  pub position: Vec3,
  /// Direction from the object's record.
  pub direction: Vec3,
  /// Holder, a box or a creature; `None` for a free-standing object.
  pub holder: Option<ObjectId>,
  /// Teleports and their cuts (`ObjectRegistry::get_teleports`); a change between two frames means the object was
  /// placed, not moved.
  pub teleports: ObjectTeleports,
  /// Cycle a walking creature plays; `None` for other objects.
  pub motion: Option<CreatureMotion>,
  /// World transforms in engine space of the bones of a creature that is down or getting up, by bone index. They
  /// replace its motion; `None` when its motion poses it.
  pub bones: Option<Arc<[Mat4]>>,
  /// Visual of the object (`ObjectRegistry::get_visuals`), the same one a creature's body is hit in; `None` without
  /// one.
  pub visual: Option<Arc<str>>,
  /// Appearance of an item's model by what is fitted to it; `None` for a model that always looks the same.
  pub appearance: Option<Arc<ItemAppearance>>,
  /// Light that the object gives, as a lamp does; `None` for other objects.
  pub light: Option<Arc<ObjectLight>>,
  /// Type of a creature, which selects the body it animates; `None` for other objects.
  pub creature_type: Option<CreatureType>,
  /// Whether it flies as a projectile or falls as a loose body, and so moves without a motion of its own.
  pub is_moving: bool,
}

impl GamePose {
  /// Returns the strongest teleport since `before`, a pose from an earlier frame of the same state; `None` when the
  /// object only moved. The caller checks for a load between the frames (`LoopRead::is_restored`).
  pub fn find_teleport_since(&self, before: &Self) -> Option<TeleportKind> {
    self.teleports.find_kind_since(&before.teleports)
  }

  /// Returns the angle `alpha` of the way from `from` to `to`, by the shorter way round.
  fn blend_angle(from: f32, to: f32, alpha: f32) -> f32 {
    from + ((to - from + PI).rem_euclid(TAU) - PI) * alpha
  }
}

impl LoopBlend for GamePose {
  /// Interpolates the position, and each direction angle by the shorter way round; the rest is taken from `next`. A
  /// still object keeps exactly the same pose. One that tumbles turns as a whole, since its angles jump as it passes
  /// the vertical.
  fn blend(&self, next: &Self, alpha: f32) -> Self {
    Self {
      position: self.position.lerp_monotonic(next.position, alpha),
      direction: if (self.is_moving || next.is_moving) && self.direction != next.direction {
        ObjectPlace::get_angles(
          ObjectPlace::get_rotation(self.direction).slerp(ObjectPlace::get_rotation(next.direction), alpha),
        )
      } else {
        Vec3::new(
          Self::blend_angle(self.direction.x, next.direction.x, alpha),
          Self::blend_angle(self.direction.y, next.direction.y, alpha),
          Self::blend_angle(self.direction.z, next.direction.z, alpha),
        )
      },
      ..next.clone()
    }
  }
}
