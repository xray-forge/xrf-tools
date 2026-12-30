/// Part of the body that a clip can move alone.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RigMask {
  pub name: String,
  pub bones: Vec<String>,
}
