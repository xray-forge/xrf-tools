use std::sync::Arc;

use xrf_game_objects::ObjectId;
use xrf_renderer::RenderSpawnGroup;

/// How one object looks while it stands online: the visual it stands as and the group a view shows it by.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GameObjectLook {
  pub id: ObjectId,
  /// One `Arc` a visual, shared by every object standing as it.
  pub visual: Arc<str>,
  pub group: RenderSpawnGroup,
}
