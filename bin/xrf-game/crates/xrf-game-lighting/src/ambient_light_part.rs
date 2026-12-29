use xrf_game_definition::Definition;

/// Second light of an object, a point of the first one's colour, such as the glow around a spot.
#[derive(Clone, Debug, Definition, PartialEq)]
pub struct AmbientLightPart {
  /// Bone of the object's visual that it hangs on. Without one it is at the object's own place.
  pub bone: Option<String>,
  /// Share of the first light's brightness.
  #[field(default = 1, min = 0)]
  pub intensity: f32,
  /// Distance that it reaches.
  #[field(above = 0, unit = "metres")]
  pub range: f32,
  /// Whether it casts shadows.
  #[field(default = false)]
  pub casts_shadows: bool,
}
