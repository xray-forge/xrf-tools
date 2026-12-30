/// Part of the body that a clip can move alone.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ClipMask {
  pub name: String,
  /// Names of its bones.
  pub bones: Vec<String>,
}
