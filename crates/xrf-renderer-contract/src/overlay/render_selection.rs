use serde::{Deserialize, Serialize};

use crate::overlay::render_selection_target::RenderSelectionTarget;

/// Selected part of a viewport's level, drawn with an outline, and with a box too for a spawned object.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RenderSelection {
  pub target: RenderSelectionTarget,
  /// Colour of the outline in sRGB, each channel from 0 to 1.
  pub color: [f32; 3],
}
