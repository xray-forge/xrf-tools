use serde::{Deserialize, Serialize};

/// Checkerboard shown where nothing is drawn, in squares of the backdrop colour and a second colour.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RenderBackdropCheckerboard {
  /// Second colour, each channel from 0 to 1.
  pub color: [f32; 3],
  /// Side of a square, in device pixels of the viewport.
  pub size: f32,
}
