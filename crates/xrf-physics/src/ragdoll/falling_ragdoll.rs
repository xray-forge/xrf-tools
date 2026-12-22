use crate::ragdoll::ragdoll_shape::RagdollShape;
use crate::ragdoll::rigid_body_state::RigidBodyState;

/// A ragdoll to step: its form and where each of its parts is, by the form's order, which the step moves.
#[derive(Debug)]
pub struct FallingRagdoll<'a> {
  pub shape: &'a RagdollShape,
  pub parts: &'a mut [RigidBodyState],
}
