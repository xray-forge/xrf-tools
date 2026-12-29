use xrf_game_definition::Definition;

/// Shafts of light in the air around a light.
#[derive(Clone, Copy, Debug, Definition, PartialEq)]
pub struct LightShaftsPart {
  /// Share of the full number of steps they are drawn with.
  #[field(default = 1, min = 0)]
  pub quality: f32,
  /// Factor of their brightness.
  #[field(default = 1, min = 0)]
  pub intensity: f32,
  /// Share of the light's range that they reach.
  #[field(default = 1, min = 0)]
  pub distance: f32,
}
