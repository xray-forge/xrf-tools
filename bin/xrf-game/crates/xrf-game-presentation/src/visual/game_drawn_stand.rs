use xrf_game_animation::CreatureKind;
use xrf_renderer_contract::RenderSpawnGroup;
use xrf_world::WorldObjectMobility;

/// Presentation of a drawn object apart from its visual.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct GameDrawnStand {
  /// Kind whose idle cycle a creature rests in; `None` for other objects and for a creature without a kind, such as a
  /// crow.
  pub(crate) idle: Option<CreatureKind>,
  /// Spawn group, by which a view may hide it; `None` for creatures.
  pub(crate) group: Option<RenderSpawnGroup>,
  /// `Movable` for a creature and for an item that shows what is fitted to it, `Static` for anything else.
  pub(crate) mobility: WorldObjectMobility,
}
