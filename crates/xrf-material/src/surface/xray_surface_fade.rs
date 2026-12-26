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

impl XraySurfaceFade {
  /// Vertex programs that colour a model by its fade: at the rim, and facing the eye.
  const RIM_PROGRAM: &'static str = "model_distort";
  const FACING_PROGRAM: &'static str = "model_distort_inv";

  /// Unlit pixel programs that multiply the texel by the vertex colour.
  const TEXEL_PROGRAMS: [&'static str; 2] = ["particle", "particle_hard"];

  /// Pixel program that writes the product of the vertex's and the texel's alpha into every channel.
  const ALPHA_ONLY_PROGRAM: &'static str = "particle_alphaonly";

  /// Returns the fade of a pass by its programs, whose names ignore case as in the engine.
  ///
  /// Returns `None` for a pass that does not fade, or whose pixel program lights or distorts.
  pub(crate) fn of_programs(vertex_program: &str, pixel_program: &str) -> Option<Self> {
    let is_facing: bool = if vertex_program.eq_ignore_ascii_case(Self::FACING_PROGRAM) {
      true
    } else if vertex_program.eq_ignore_ascii_case(Self::RIM_PROGRAM) {
      false
    } else {
      return None;
    };
    let is_alpha_only: bool = if pixel_program.eq_ignore_ascii_case(Self::ALPHA_ONLY_PROGRAM) {
      true
    } else if Self::TEXEL_PROGRAMS
      .iter()
      .any(|program| pixel_program.eq_ignore_ascii_case(program))
    {
      false
    } else {
      return None;
    };

    Some(Self {
      is_facing,
      is_alpha_only,
    })
  }
}
