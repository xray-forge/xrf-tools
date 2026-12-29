use uuid::Uuid;
use xrf_game_graph::WorldGraph;

/// What a new game reads of its spawn: its identity and world graph. Definitions place its objects and patrols.
pub struct GameSpawn {
  /// GUID from the spawn's header, which X-Ray matches saves against and recordings name their tree by.
  pub guid: Uuid,
  pub graph: WorldGraph,
}
