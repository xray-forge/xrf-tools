use std::sync::Arc;

use xrf_game_objects::ObjectId;
use xrf_math::glam::Vec3;
use xrf_renderer::RenderSpawnGroup;

/// How one object looks while it stands online: the visual it stands as, the cycle posing it and the group a view shows
/// it by.
#[derive(Clone, Debug, PartialEq)]
pub struct GameObjectLook {
  pub id: ObjectId,
  /// One `Arc` a visual, shared by every object standing as it.
  pub visual: Arc<str>,
  /// The cycle whose first frame poses it, a creature's rest by its class; none for the visual's own `idle`, as a
  /// spawned prop's. One `Arc` a cycle.
  pub pose: Option<Arc<str>>,
  /// The level viewer's spawn group of a spawned object; none for a creature, which no group holds.
  pub group: Option<RenderSpawnGroup>,
  /// How far from its record's place it is drawn, in the engine's space, for display alone: a squad member's place in
  /// a ring round its squad's point, zero for anything else.
  pub offset: Vec3,
}
