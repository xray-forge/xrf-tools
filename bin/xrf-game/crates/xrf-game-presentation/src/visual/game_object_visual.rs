use std::sync::Arc;

use xrf_game_objects::ObjectId;
use xrf_renderer_contract::RenderSpawnGroup;
use xrf_world::WorldObjectMobility;

/// Visual of an online object with its idle cycle, spawn group and mobility.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct GameObjectVisual {
  pub(crate) id: ObjectId,
  /// Name of the visual, shared with the registry.
  pub(crate) visual: Arc<str>,
  /// Cycle whose first frame poses the object: a creature kind's idle, or `None` for the visual's own `idle`.
  pub(crate) pose: Option<Arc<str>>,
  /// Spawn group, by which a view may hide it; `None` for creatures.
  pub(crate) group: Option<RenderSpawnGroup>,
  /// `Movable` for a creature and for an item that shows what is fitted to it, `Static` for anything else.
  pub(crate) mobility: WorldObjectMobility,
}
