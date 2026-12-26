use serde::{Deserialize, Serialize};

use crate::feature::tracing::render_trace_size::RenderTraceSize;

/// Screen-space reflections in use.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RenderAppliedReflections {
  /// Multiplier of the surfaces' reflections and of the puddles' coat.
  pub intensity: f32,
  /// Resolution the rays are traced at; `steps` is the most cells of the depth pyramid a ray crosses.
  pub trace_size: RenderTraceSize,
  pub steps: u32,
}
