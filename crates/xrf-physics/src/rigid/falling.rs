use oxijolt::BodyId;
use xrf_error::XrfResult;

use crate::rigid::fall_solver::FallSolver;
use crate::rigid::rigid_body_state::RigidBodyState;
use crate::rigid::step_bounds::StepBounds;

/// What falls as one in a step: a single body, or several held together by joints.
pub(crate) trait Falling: Send {
  /// How its contacts are solved.
  const SOLVER: FallSolver;

  /// Returns the box it stays within over `step` seconds at its present speed.
  fn find_bounds(&self, step: f32) -> StepBounds;

  /// Returns the states of its bodies.
  fn get_states(&self) -> &[RigidBodyState];

  /// Returns the states of its bodies, for the step to write.
  fn get_states_mut(&mut self) -> &mut [RigidBodyState];

  /// Creates its bodies in `world`, with their places but not yet their velocities, and returns them in the order of
  /// its states.
  fn insert(&self, world: &mut oxijolt::PhysicsWorld) -> XrfResult<Vec<BodyId>>;
}
