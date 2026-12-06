use std::sync::Arc;

use xrf_game_graph::{GameGraph, GamePatrols};
use xrf_game_simulation::SimulationConfig;

/// Read-only A-Life data loaded once at game start: the game graph, spawn patrols, and simulation configs (squads,
/// smart terrains, start positions). The seed belongs to the game.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct AlifeData {
  pub graph: Arc<GameGraph>,
  pub patrols: Arc<GamePatrols>,
  pub simulation: Arc<SimulationConfig>,
}
