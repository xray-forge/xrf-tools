use xrf_game_objects::ObjectPlace;
use xrf_game_serialization::StateSerialize;
use xrf_math::glam::{Quat, Vec3};
use xrf_physics::RigidBodyState;

/// Motion of a loose object while it falls, all that the next step needs beside the object's position. One at rest has
/// none: its place is its record's alone.
#[derive(Clone, Copy, Debug, Default, PartialEq, StateSerialize)]
pub struct RigidBody {
  /// Rotation, which the angles of the object's record follow.
  pub rotation: Quat,
  /// Velocity of the centre of mass, in metres a second.
  pub velocity: Vec3,
  /// Angular velocity about the centre of mass, in radians a second.
  pub spin: Vec3,
  /// Place it returns to if it falls out of the level.
  pub origin: Vec3,
  /// Position and rotation it has stayed near for `calm` seconds.
  pub anchor: Vec3,
  pub anchor_rotation: Quat,
  /// Seconds it has hardly moved. It rests once this is long enough.
  pub calm: f32,
  /// Total seconds it has touched anything. One that never comes to rest is stopped by this.
  pub grounded: f32,
}

impl RigidBody {
  /// Creates the motion of an object at rest at `place`, from which it starts to fall. It returns to `origin` if it
  /// falls out of the level.
  pub(crate) fn of_rest(place: ObjectPlace, origin: Vec3) -> Self {
    let rotation: Quat = ObjectPlace::get_rotation(place.direction);

    Self {
      rotation,
      origin,
      anchor: place.position,
      anchor_rotation: rotation,
      ..Self::default()
    }
  }

  /// Returns the state the physics steps, of an object at `position`.
  pub(crate) fn to_state(self, position: Vec3) -> RigidBodyState {
    RigidBodyState {
      position,
      rotation: self.rotation,
      linear_velocity: self.velocity,
      angular_velocity: self.spin,
    }
  }
}
