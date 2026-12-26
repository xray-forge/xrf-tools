use xrf_game_objects::{ObjectId, ObjectRegistry};
use xrf_math::glam::Vec3;
use xrf_physics::{CharacterControllerSettings, RagdollShape, RigidBodyState, StillBody};

use crate::knockdown::stand::get_up::GetUp;
use crate::knockdown::state::knockdown::Knockdown;

/// Bodies of the knocked down, as their visuals and motions give them, and the bodies standing around them.
pub trait KnockdownBodies: Sync {
  /// Returns the ragdoll of creature `id`, or `None` without a body or when its bones make none.
  fn find_ragdoll(&self, id: ObjectId) -> Option<&RagdollShape>;

  /// Returns the parts of creature `id`'s ragdoll as posed now, each moving as its motion moved it. `down` is its row
  /// when it gets up, `None` when it stands.
  fn find_parts(&self, objects: &ObjectRegistry, id: ObjectId, down: Option<&Knockdown>) -> Vec<RigidBodyState>;

  /// Returns the ways creature `id` may get up from `parts`, the one nearest to how it lies first.
  fn list_get_ups(&self, id: ObjectId, parts: &[RigidBodyState]) -> Vec<GetUp>;

  /// Returns the character creature `id` stands as, or `None` for one without a form.
  fn find_character(&self, objects: &ObjectRegistry, id: ObjectId) -> Option<CharacterControllerSettings>;

  /// Returns the props and standing creatures within `reach` metres of any of `centers`, in an order that depends only
  /// on the game's state.
  fn list_still(&self, objects: &ObjectRegistry, centers: &[Vec3], reach: f32) -> Vec<StillBody<'_>>;
}
