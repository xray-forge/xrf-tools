/// Place of a clip that plays over another.
#[derive(Clone, Debug, PartialEq)]
pub struct ClipLayer {
  /// Bone it plays on, with those below it.
  pub bone: String,
  /// Weight over what is below it.
  pub weight: f32,
}
