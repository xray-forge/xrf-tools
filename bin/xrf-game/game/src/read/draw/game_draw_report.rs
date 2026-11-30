use std::sync::Arc;

use xrf_game_graph::GameGraph;
use xrf_math::glam::Vec3;

use crate::read::draw::game_draw_squad::GameDrawSquad;
use crate::read::draw::game_draw_switch::GameDrawSwitch;

/// What the drawing read of the state for the kinds it asked, places in the engine's space; each kind not asked is
/// left empty.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct GameDrawReport {
  /// The graph level shown, none for a level the graph holds no vertices on.
  pub level: Option<u8>,
  pub squads: Vec<GameDrawSquad>,
  /// Where each smart terrain on the shown level stands.
  pub smarts: Vec<Vec3>,
  /// None where the registry holds no record of the actor, or the switch was not asked.
  pub switch: Option<GameDrawSwitch>,
  /// The whole game graph, shared, never copied: it never changes during a game.
  pub graph: Option<Arc<GameGraph>>,
}
