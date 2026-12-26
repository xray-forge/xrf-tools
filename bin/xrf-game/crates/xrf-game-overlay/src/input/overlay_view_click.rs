/// Left click on the game view outside everything the overlay shows, while a picking hold is on (`OverlayHold`).
///
/// It is in points from the window's top left, which the renderer's picking takes as CSS pixels.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct OverlayViewClick {
  pub x: f32,
  pub y: f32,
}
