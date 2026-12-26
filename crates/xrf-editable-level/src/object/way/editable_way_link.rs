/// Link between two points of a way, `SWPLink`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EditableWayLink {
  /// Index of the target point in the way's points.
  pub to: usize,
  pub probability: f32,
}
