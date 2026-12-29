use uuid::Uuid;
use xrf_game_graph::{GamePatrols, WorldGraph};

/// What a new game reads of its spawn: its identity, world graph and patrol paths. Definitions place its objects.
pub struct GameSpawn {
  /// GUID from the spawn's header, which X-Ray matches saves against and recordings name their tree by.
  pub guid: Uuid,
  pub graph: WorldGraph,
  pub patrols: GamePatrols,
}
