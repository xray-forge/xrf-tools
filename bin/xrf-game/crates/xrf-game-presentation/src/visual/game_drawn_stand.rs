use xrf_game_animation::CreatureKind;
use xrf_renderer_contract::RenderSpawnGroup;
use xrf_world::WorldObjectMobility;

/// How a drawn object stands, short of its visual: the kind whose idle a creature rests in, its level viewer group and
/// its mobility.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct GameDrawnStand {
  /// Kind whose idle a creature rests in; `None` for anything else and a creature of no kind, as a crow.
  pub(crate) idle: Option<CreatureKind>,
  /// Level viewer spawn group; `None` for creatures.
  pub(crate) group: Option<RenderSpawnGroup>,
  /// `Movable` for a creature, which may walk; `Static` for anything else.
  pub(crate) mobility: WorldObjectMobility,
}
