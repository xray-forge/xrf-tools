use serde::{Deserialize, Serialize};

/// Content of a capture: the presented frame with developer readouts, panels and tool drawings, or the world alone, as
/// the console's bare `screenshot` takes it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GameCaptureMode {
  /// Presented frame, overlay included.
  #[default]
  Tools,
  /// World alone, without egui overlay, tool drawings or outlines.
  Clean,
}
