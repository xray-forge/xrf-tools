use serde::Serialize;

/// Light that a self-lit surface writes into the light buffer, before the lights are added.
///
/// Its script has `emissive(true)` in the base pass and one of the engine's emissive programs in `l_special`.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum XraySurfaceEmission {
  /// `accum_emissive.ps` of `models\selflight`: 16 in every channel, specular included, which washes out all but pure
  /// colours to white.
  Bright,
  /// `accum_emissivel.ps` of `models\selflightl`: 1 in colour and 0 in specular, which shows the albedo unchanged.
  Dim,
}

impl XraySurfaceEmission {
  /// Pixel program of a dim surface; any other program in a self-lit script makes a bright one.
  const DIM_PROGRAM: &'static str = "accum_emissivel";

  /// Returns the emission of a self-lit script, by the pixel program of its special pass.
  pub(crate) fn of_program(pixel_program: &str) -> Self {
    if pixel_program.eq_ignore_ascii_case(Self::DIM_PROGRAM) {
      Self::Dim
    } else {
      Self::Bright
    }
  }

  /// Returns the light written into each colour channel.
  pub const fn get_light(self) -> f32 {
    match self {
      Self::Bright => 16.0,
      Self::Dim => 1.0,
    }
  }
}
