use serde::{Deserialize, Serialize};

/// Part of a slow frame that grew the most over its usual time.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum RenderHitchCause {
  /// The GPU's work.
  Gpu,
  /// The render thread's own work.
  RenderThread,
  /// The wait for the window's next image while the GPU took no longer than usual, or was not timed.
  Swapchain,
  /// Anything else, such as pacing or a present that blocked.
  Other,
}
