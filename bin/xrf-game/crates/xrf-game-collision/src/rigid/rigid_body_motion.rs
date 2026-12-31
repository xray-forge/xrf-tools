use xrf_game_objects::{ObjectId, ObjectPlace};
use xrf_math::Aabb;
use xrf_math::glam::{Quat, Vec3};
use xrf_physics::{ObstacleShape, PhysicsWorld, RigidBodyState};

use crate::rigid::rigid_body::RigidBody;

/// Object that falls through one step: before the step, and once stepped, after it.
pub(crate) struct RigidBodyMotion {
  pub(crate) id: ObjectId,
  pub(crate) shape: ObstacleShape,
  pub(crate) mass: f32,
  /// Place of its record before the step.
  pub(crate) place: ObjectPlace,
  pub(crate) before: RigidBody,
  pub(crate) state: RigidBodyState,
}

impl RigidBodyMotion {
  /// Most metres any point of a body moves while it counts as hardly moving. One in a pile may tremble within this, so
  /// its speed tells less.
  const REST_DRIFT: f32 = 0.015;

  /// Seconds a body hardly moves before it rests.
  const REST_TIME: f32 = 0.5;

  /// Most seconds on the ground before a body counts as still, such as one twitching between two stones.
  const MOST_GROUND_TIME: f32 = 5.0;

  /// Least change in m/s in a step, gravity aside, to the velocity of a body that touches something.
  const TOUCH_SPEED: f32 = 0.05;

  /// Returns its motion after the step of `seconds`.
  pub(crate) fn find_after(&self, seconds: f32) -> RigidBody {
    let RigidBodyState {
      rotation,
      linear_velocity: velocity,
      angular_velocity: spin,
      position,
    } = self.state;
    let drift: f32 = position.distance(self.before.anchor)
      + rotation.angle_between(self.before.anchor_rotation) * self.shape.get_reach();
    let (anchor, anchor_rotation, calm): (Vec3, Quat, f32) = if drift < Self::REST_DRIFT {
      (
        self.before.anchor,
        self.before.anchor_rotation,
        self.before.calm + seconds,
      )
    } else {
      (position, rotation, 0.0)
    };
    let is_touching: bool =
      (velocity - self.before.velocity - PhysicsWorld::GRAVITY * seconds).length() > Self::TOUCH_SPEED;

    RigidBody {
      rotation,
      velocity,
      spin,
      origin: self.before.origin,
      anchor,
      anchor_rotation,
      calm,
      grounded: self.before.grounded + if is_touching { seconds } else { 0.0 },
    }
  }

  /// Returns whether a body whose motion is now `after` has been still for long enough to rest.
  pub(crate) fn is_calm(after: &RigidBody) -> bool {
    after.calm >= Self::REST_TIME
  }

  /// Returns whether a body whose motion is now `after` has moved on the ground for too long to wait for it.
  pub(crate) fn is_worn_out(after: &RigidBody) -> bool {
    after.grounded >= Self::MOST_GROUND_TIME
  }

  /// Returns the box around it after the step.
  pub(crate) fn find_bounds(&self) -> Aabb {
    self.shape.find_bounds(self.state.get_place())
  }

  /// Returns the position, after the step once it is stepped.
  pub(crate) fn get_position(&self) -> Vec3 {
    self.state.position
  }
}
