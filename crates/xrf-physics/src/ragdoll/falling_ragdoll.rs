use std::iter;

use oxijolt::{Activation, BodyId, JointTransform, RVec3, RagdollId, SkeletonPose};
use xrf_error::{XrfError, XrfResult};

use crate::jolt::jolt_vectors::JoltVectors;
use crate::ragdoll::ragdoll_shape::RagdollShape;
use crate::rigid::fall_solver::FallSolver;
use crate::rigid::falling::Falling;
use crate::rigid::rigid_body_state::RigidBodyState;
use crate::rigid::step_bounds::StepBounds;
use crate::world::physics_world::PhysicsWorld;

/// Ragdoll to step: its form and the state of each part, in the form's order, which the step updates.
#[derive(Debug)]
pub struct FallingRagdoll<'a> {
  pub shape: &'a RagdollShape,
  pub parts: &'a mut [RigidBodyState],
}

impl Falling for FallingRagdoll<'_> {
  const SOLVER: FallSolver = FallSolver::THICK;

  fn find_bounds(&self, step: f32) -> StepBounds {
    StepBounds::of_all(
      iter::zip(self.shape.get_shapes(), &*self.parts).map(|(shape, part)| StepBounds::of_moving(shape, part, step)),
    )
  }

  fn get_states(&self) -> &[RigidBodyState] {
    self.parts
  }

  fn get_states_mut(&mut self) -> &mut [RigidBodyState] {
    self.parts
  }

  fn insert(&self, world: &mut oxijolt::PhysicsWorld) -> XrfResult<Vec<BodyId>> {
    if self.parts.len() != self.shape.count_parts() {
      return Err(XrfError::invalid(format!(
        "A ragdoll of {} parts is given {}",
        self.shape.count_parts(),
        self.parts.len()
      )));
    }

    let pose: SkeletonPose = SkeletonPose {
      root_offset: RVec3::ZERO,
      joints: self
        .parts
        .iter()
        .map(|part| JointTransform {
          translation: JoltVectors::create_vector(part.position),
          rotation: JoltVectors::create_rotation(part.rotation),
        })
        .collect(),
    };
    let id: RagdollId = world
      .create_ragdoll(self.shape.get_settings(), Some(&pose), Activation::Activate)
      .map_err(PhysicsWorld::create_error)?;

    Ok(
      world
        .ragdoll(id)
        .map_err(PhysicsWorld::create_error)?
        .body_ids()
        .to_vec(),
    )
  }
}
