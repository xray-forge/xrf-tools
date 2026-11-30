/// Where the pointer stands in the window, in its logical units from the top left corner.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PlatformPointer {
  /// Units from the window's left edge.
  pub x: f32,
  /// Units from the window's top edge.
  pub y: f32,
}
