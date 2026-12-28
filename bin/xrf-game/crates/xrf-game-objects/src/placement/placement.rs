use xray_spawn::AlifeObject;
use xrf_game_graph::LevelId;

use crate::placement::placement_key::PlacementKey;
use crate::placement::story_id::StoryId;

/// Object that the world places in a new game.
#[derive(Clone, Debug, PartialEq)]
pub struct Placement {
  pub key: PlacementKey,
  /// Level it stands on; `None` off the graph.
  pub level: Option<LevelId>,
  /// Name that scripts know the object by.
  pub story_id: Option<StoryId>,
  /// Placement of the object that holds it.
  pub holder: Option<PlacementKey>,
  /// What stands there, as X-Ray's packets tell it.
  pub object: AlifeObject,
}
