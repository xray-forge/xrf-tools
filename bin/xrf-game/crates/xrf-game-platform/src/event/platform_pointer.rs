/// Pointer position in window logical units from the top left.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PlatformPointer {
  /// Units from the left edge.
  pub x: f32,
  /// Units from the top edge.
  pub y: f32,
}
