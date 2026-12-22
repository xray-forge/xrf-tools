use std::sync::Arc;

use xrf_game_graph::GameGraph;
use xrf_game_movement::MovementLadder;
use xrf_game_server::{GameCreatureFall, GameCreaturePath};
use xrf_math::glam::Vec3;

use crate::read::draw::game_draw_squad::GameDrawSquad;
use crate::read::draw::game_draw_switch::GameDrawSwitch;

/// Drawing read result for the requested kinds, in engine space; unrequested kinds are empty.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct GameDrawReport {
  /// Shown graph level; `None` when the graph has no vertices there.
  pub(crate) level: Option<u8>,
  pub(crate) squads: Vec<GameDrawSquad>,
  /// Smart terrain positions on the shown level.
  pub(crate) smarts: Vec<Vec3>,
  /// Switch; `None` without an actor record or when not requested.
  pub(crate) switch: Option<GameDrawSwitch>,
  /// Whole game graph, shared since it never changes during a game.
  pub(crate) graph: Option<Arc<GameGraph>>,
  /// Ladders of the shown level.
  pub(crate) ladders: Vec<MovementLadder>,
  /// Ways of the creatures sent somewhere, the nearest to the player first.
  pub(crate) paths: Vec<GameCreaturePath>,
  /// Creatures off their feet or worn down by hits, the nearest to the player first.
  pub(crate) falls: Vec<GameCreatureFall>,
}
