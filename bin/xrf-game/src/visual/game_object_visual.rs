use std::sync::Arc;

use xrf_game_objects::ObjectId;
use xrf_renderer_contract::RenderSpawnGroup;
use xrf_world::WorldObjectMobility;

/// Online object's visual as it is drawn: its model, posing cycle, display group and mobility.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct GameObjectVisual {
  pub id: ObjectId,
  /// Visual, the registry's `Arc`, shared by every frame naming it.
  pub visual: Arc<str>,
  /// Cycle whose first frame poses it, a creature's kind idle; `None` for the visual's own `idle`, as with props. One
  /// `Arc` per cycle.
  pub pose: Option<Arc<str>>,
  /// Level viewer spawn group; `None` for creatures.
  pub group: Option<RenderSpawnGroup>,
  /// `Movable` for a creature, which may walk, for its whole life; `Static` for anything else.
  pub mobility: WorldObjectMobility,
}
