use serde::{Deserialize, Serialize};

/// Render thread time a frame by phase, as means in milliseconds over the report's span.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RenderFramePhases {
  /// Advancing cameras and weathers, passing the world's updates to the scenes, and uploading textures that arrived.
  pub update: f32,
  /// Waiting for the window's next image.
  pub acquire: f32,
  /// Requesting what each view draws with: overlays, weather textures and parallax heights.
  pub load: f32,
  /// Preparing the frame: uniforms, culling arguments, lights, particles and water.
  pub prepare: f32,
  /// Recording the level's passes and the window's own pass.
  pub record: f32,
  /// Preparing the window pass's pipelines for each window's image format.
  pub compose: f32,
  /// Encoding the recorded passes into the graphics API's commands, which wgpu does when an encoder finishes.
  pub encode: f32,
  /// Submitting the encoded frame to the queue.
  pub submit: f32,
  /// Presenting the frame.
  pub present: f32,
}
