/// Left click on the game view, outside every layer element, while the drawer or tools mode is on; in points from the
/// window's top left, the units the renderer picks by (its CSS pixels).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DeveloperViewClick {
  pub x: f32,
  pub y: f32,
}
