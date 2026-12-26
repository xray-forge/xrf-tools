use crate::ragdoll::ragdoll_shape::RagdollShape;
use crate::ragdoll::rigid_body_state::RigidBodyState;

/// Ragdoll to step: its form and the state of each part, in the form's order, which the step updates.
#[derive(Debug)]
pub struct FallingRagdoll<'a> {
  pub shape: &'a RagdollShape,
  pub parts: &'a mut [RigidBodyState],
}
