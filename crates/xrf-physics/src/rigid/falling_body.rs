use std::slice;

use oxijolt::{BodyId, BodySettings, MotionQuality, ObjectLayer};
use xrf_error::XrfResult;

use crate::jolt::jolt_vectors::JoltVectors;
use crate::obstacle::obstacle_shape::ObstacleShape;
use crate::rigid::fall_solver::FallSolver;
use crate::rigid::falling::Falling;
use crate::rigid::rigid_body_state::RigidBodyState;
use crate::rigid::step_bounds::StepBounds;
use crate::world::physics_world::PhysicsWorld;

/// Loose body to step: its form, its mass and its state, which the step updates.
#[derive(Debug)]
pub struct FallingBody<'a> {
  pub shape: &'a ObstacleShape,
  /// Mass in kilograms, above zero.
  pub mass: f32,
  pub state: &'a mut RigidBodyState,
}

impl FallingBody<'_> {
  /// Fraction of the speed it meets a surface at that it bounces back with.
  const RESTITUTION: f32 = 0.2;

  /// Fraction of its spin it loses each second, so that a round one stops rolling.
  const ANGULAR_DAMPING: f32 = 0.6;
}

impl Falling for FallingBody<'_> {
  const SOLVER: FallSolver = FallSolver::THIN;

  fn find_bounds(&self, step: f32) -> StepBounds {
    StepBounds::of_moving(self.shape, self.state, step)
  }

  fn get_states(&self) -> &[RigidBodyState] {
    slice::from_ref(self.state)
  }

  fn get_states_mut(&mut self) -> &mut [RigidBodyState] {
    slice::from_mut(self.state)
  }

  fn insert(&self, world: &mut oxijolt::PhysicsWorld) -> XrfResult<Vec<BodyId>> {
    world
      .create_body(
        self.shape.get_shape(),
        &BodySettings::new_dynamic()
          .object_layer(ObjectLayer::MOVING)
          .position(JoltVectors::create_position(self.state.position))
          .rotation(JoltVectors::create_rotation(self.state.rotation))
          .mass(self.mass)
          .friction(PhysicsWorld::FALL_FRICTION)
          .restitution(Self::RESTITUTION)
          .angular_damping(Self::ANGULAR_DAMPING)
          // A thin one is swept, or a fast one would end a step under the ground.
          .motion_quality(MotionQuality::LinearCast),
      )
      .map(|body| vec![body])
      .map_err(PhysicsWorld::create_error)
  }
}
