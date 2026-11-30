use serde::{Deserialize, Serialize};

/// What a capture holds: the frame as the window presents it, the developer's readouts, panels and what the tools draw
/// into the view included, which is how an agent reads a panel; or the world alone, as the console's bare `screenshot`
/// takes it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GameCaptureMode {
  /// The frame the window presents, the developer layer and all.
  #[default]
  Tools,
  /// The world alone: no developer layer, no overlay, no outline.
  Clean,
}
