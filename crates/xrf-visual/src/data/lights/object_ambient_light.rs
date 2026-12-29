/// Point light that an object gives besides its main one, such as the glow around a spot.
#[derive(Clone, Debug, PartialEq)]
pub struct ObjectAmbientLight {
  /// Bone the light hangs on; empty for the object itself.
  pub bone: String,
  /// Share of the main light's colour.
  pub power: f32,
  pub range: f32,
  pub is_shadowed: bool,
}
