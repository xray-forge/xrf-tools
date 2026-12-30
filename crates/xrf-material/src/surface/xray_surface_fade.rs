use serde::Serialize;

/// Unlit drawing of a model that fades by its angle to the eye.
///
/// The script's base pass colours each vertex by the fade (`model_distort` or `model_distort_inv`) and uses a particle
/// pixel program.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct XraySurfaceFade {
  /// Whether the surface is strongest where it faces the eye, `|dot(view, normal)|` (`model_distort_inv`), instead of
  /// at its rim, `1 - |dot(view, normal)|` (`model_distort`).
  pub is_facing: bool,
  /// Whether every channel is the faded alpha (`particle_alphaonly`), instead of the texel times the fade (`particle`,
  /// `particle_hard`).
  pub is_alpha_only: bool,
}
