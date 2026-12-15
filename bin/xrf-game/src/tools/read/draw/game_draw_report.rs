use std::sync::Arc;

use xrf_game_graph::GameGraph;
use xrf_game_movement::MovementLadder;
use xrf_math::glam::Vec3;

use crate::tools::read::draw::game_draw_squad::GameDrawSquad;
use crate::tools::read::draw::game_draw_switch::GameDrawSwitch;

/// Drawing read result for the requested kinds, in engine space; unrequested kinds are empty.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct GameDrawReport {
  /// Shown graph level; `None` when the graph has no vertices there.
  pub level: Option<u8>,
  pub squads: Vec<GameDrawSquad>,
  /// Smart terrain positions on the shown level.
  pub smarts: Vec<Vec3>,
  /// Switch; `None` without an actor record or when not requested.
  pub switch: Option<GameDrawSwitch>,
  /// Whole game graph, shared since it never changes during a game.
  pub graph: Option<Arc<GameGraph>>,
  /// Ladders of the shown level.
  pub ladders: Vec<MovementLadder>,
}
