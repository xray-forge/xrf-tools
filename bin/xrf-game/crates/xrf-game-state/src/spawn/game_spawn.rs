use uuid::Uuid;
use xrf_game_graph::{GamePatrols, WorldGraph};
use xrf_game_objects::Placements;

use crate::spawn::placement_parts::PlacementParts;

/// Tree spawn read in one pass: its identity, placements and their parts, game graph and patrol paths.
pub struct GameSpawn {
  /// GUID from the spawn's header, which X-Ray matches saves against and recordings name their tree by.
  pub guid: Uuid,
  pub placements: Placements,
  pub parts: PlacementParts,
  pub graph: WorldGraph,
  pub patrols: GamePatrols,
}
