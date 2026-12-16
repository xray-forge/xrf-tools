use serde::{Deserialize, Serialize};

use crate::description::game_description::GameDescription;

/// The result a `describe` request answers with: the game's description, the whole catalog its build holds whatever
/// the run, and whether this run is a development one, running what the description marks `development`. The digest
/// a `ready` event and an attach file carry is the description's alone (`GameDescriptionDigest`), one per build.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct GameDescribeResult {
  /// What the build offers: its command line, its console's commands, each with its availability, and its reads.
  pub description: GameDescription,
  /// Whether the run is a development one (`--development`, else the build's own level), as its `ready` event and
  /// attach file say.
  #[serde(rename = "development")]
  pub is_development: bool,
}
