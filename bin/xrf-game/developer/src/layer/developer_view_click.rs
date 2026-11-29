/// A left click on the game's view while the drawer is open or tools mode is on, where no bar, drawer, panel, readout or
/// menu of the layer stood, in points from the window's top left corner: the units the renderer picks by (its CSS
/// pixels).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DeveloperViewClick {
  pub x: f32,
  pub y: f32,
}
