use serde::{Deserialize, Serialize};

use crate::report::frame::render_hitch_cause::RenderHitchCause;

/// Frame that took clearly longer than the ones before it. Times are in milliseconds.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RenderFrameHitch {
  pub cause: RenderHitchCause,
  /// Time since the previous present.
  pub frame_time: f32,
  /// Median frame time of about the last second.
  pub usual_frame_time: f32,
  /// Wait for the window's next image.
  pub image_wait: f32,
  /// Render thread work, without its waits.
  pub cpu_time: f32,
  /// Longest GPU time among the earlier frames that this one could wait for, or `None` when they were not timed.
  pub gpu_time: Option<f32>,
}
