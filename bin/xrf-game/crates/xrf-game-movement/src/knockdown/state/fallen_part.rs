use xrf_game_archive::Archived;
use xrf_math::glam::{Quat, Vec3};
use xrf_physics::RigidBodyState;

/// A part of a fallen body as the game keeps it between steps: all the physics needs to fall it on, bit for bit.
#[derive(Clone, Copy, Debug, Default, PartialEq, Archived)]
pub(crate) struct FallenPart {
  pub(crate) position: Vec3,
  pub(crate) rotation: Quat,
  pub(crate) velocity: Vec3,
  pub(crate) spin: Vec3,
}

impl FallenPart {
  pub(crate) fn to_state(self) -> RigidBodyState {
    let Self {
      position,
      rotation,
      velocity,
      spin,
    } = self;

    RigidBodyState {
      position,
      rotation,
      linear_velocity: velocity,
      angular_velocity: spin,
    }
  }
}

impl From<RigidBodyState> for FallenPart {
  fn from(state: RigidBodyState) -> Self {
    Self {
      position: state.position,
      rotation: state.rotation,
      velocity: state.linear_velocity,
      spin: state.angular_velocity,
    }
  }
}
