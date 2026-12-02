use serde::{Deserialize, Serialize};

/// Capture content: the presented frame with developer readouts, panels and tool drawings, which is how agents read a
/// panel, or the world alone, as the console's bare `screenshot` takes it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GameCaptureMode {
  /// Presented frame, developer layer included.
  #[default]
  Tools,
  /// World alone: no developer layer, overlay or outline.
  Clean,
}
