/// Something that happens in a clip, such as a foot on the ground. Several marks may have one name.
#[derive(Clone, Debug, PartialEq)]
pub struct ClipMark {
  pub name: String,
  /// Second of the clip, as keyed, at which it starts.
  pub start: f32,
  /// Second at which it ends.
  pub end: f32,
}
