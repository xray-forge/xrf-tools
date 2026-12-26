use serde::{Deserialize, Serialize};

/// Particle systems of a level over the report's span.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RenderParticlesReport {
  /// Effects that are playing; each effect of a group counts.
  pub effects: u32,
  /// Living particles of those effects.
  pub particles: u32,
  /// Effects updated on the last counted frame, drawn or scheduled.
  pub simulated: u32,
  /// Effects drawn on the last frame counted.
  pub drawn: u32,
  /// Mean time a frame spent simulating them on the render thread's workers, in milliseconds.
  pub simulation_time: f32,
}
