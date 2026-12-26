use serde::{Deserialize, Serialize};

use crate::description::game_description::GameDescription;

/// Result of a `describe` request: the description of the build and the level of this run. The description covers the
/// whole build in every run, so its digest in the `ready` event and the attach file is one per build.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct GameDescribeResult {
  /// Description of the build's command line, console commands and reads.
  pub description: GameDescription,
  /// Whether this is a development run (`--development`, otherwise the build's default level), as in the `ready` event
  /// and the attach file. Only such a run has the entries marked `development`.
  #[serde(rename = "development")]
  pub is_development: bool,
}
