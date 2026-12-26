use serde::{Deserialize, Serialize};

/// Request for consecutive frames of a viewport, a fixed time step apart, each read back as a screenshot with its
/// G-buffer flags.
///
/// The sequence runs on its own clock and first restarts everything the view carries between frames, such as the wind's
/// drift and the temporal history. Two sequences from the same time therefore draw the same scene.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RenderSequenceCapture {
  /// Scene time of the first frame, in seconds since the level began opening.
  pub at: f64,
  /// Seconds between two frames.
  pub step: f32,
  /// Frames drawn after the restart and before the first one read back, so effects that accumulate over frames settle.
  pub warm_up_frames: u32,
  /// Number of consecutive frames read back.
  pub frames: u32,
  /// Jittered samples drawn for each frame of a reference sequence, or `None` for the frames as the view resolves them.
  ///
  /// A reference draws the samples unresolved, at the viewport's own size and with the clock held. Their average is the
  /// result an ideal temporal resolve converges to.
  pub temporal_samples: Option<u32>,
}
