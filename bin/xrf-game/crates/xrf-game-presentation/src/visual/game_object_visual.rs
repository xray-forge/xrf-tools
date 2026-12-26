use std::sync::Arc;

use xrf_game_objects::ObjectId;
use xrf_renderer_contract::RenderSpawnGroup;
use xrf_world::WorldObjectMobility;

/// Visual of an online object with its idle cycle, viewer group and mobility.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct GameObjectVisual {
  pub(crate) id: ObjectId,
  /// Name of the visual, shared with the registry.
  pub(crate) visual: Arc<str>,
  /// Cycle whose first frame poses the object: a creature kind's idle, or `None` for the visual's own `idle`.
  pub(crate) pose: Option<Arc<str>>,
  /// Spawn group of the level viewer; `None` for creatures.
  pub(crate) group: Option<RenderSpawnGroup>,
  /// `Movable` for a creature for its whole life, `Static` for anything else.
  pub(crate) mobility: WorldObjectMobility,
}
