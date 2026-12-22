use xrf_game_objects::{ObjectId, ObjectRegistry};
use xrf_math::glam::Vec3;
use xrf_physics::{CharacterControllerSettings, RagdollShape, RigidBodyState, StillBody};

use crate::knockdown::stand::get_up::GetUp;
use crate::knockdown::state::knockdown::Knockdown;

/// The bodies knockdowns fall, as their visuals make them and their motions pose them, and what stands around them.
pub trait KnockdownBodies: Sync {
  /// Returns the ragdoll creature `id` falls as; `None` for one without a body, or one whose bones make none.
  fn find_ragdoll(&self, id: ObjectId) -> Option<&RagdollShape>;

  /// Returns the parts of creature `id`'s ragdoll as it is posed now, each going on as its motion moved it: a standing
  /// one, or one `down` that gets up.
  fn find_parts(&self, objects: &ObjectRegistry, id: ObjectId, down: Option<&Knockdown>) -> Vec<RigidBodyState>;

  /// Returns the ways creature `id` may get up from `parts`, the one lying nearest them first.
  fn list_get_ups(&self, id: ObjectId, parts: &[RigidBodyState]) -> Vec<GetUp>;

  /// Returns the character creature `id` stands as; `None` for one of no form.
  fn find_character(&self, objects: &ObjectRegistry, id: ObjectId) -> Option<CharacterControllerSettings>;

  /// Returns the props and the standing creatures within `reach` metres of any of `centers`, in an order the game's
  /// state alone decides.
  fn list_still(&self, objects: &ObjectRegistry, centers: &[Vec3], reach: f32) -> Vec<StillBody<'_>>;
}
