/// Window the host draws over: its drawable size in device pixels and its scales.
///
/// One scale is device pixels per egui point; the other is device pixels per window coordinate unit, used by mouse
/// positions.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct OverlayView {
  pub width: u32,
  pub height: u32,
  pub scale: f32,
  pub pixel_density: f32,
}

impl OverlayView {
  /// Minimum layout scale, so a window reporting zero still lays out.
  const MIN_SCALE: f32 = 0.5;

  /// Returns device pixels per point, at least `MIN_SCALE`.
  pub fn get_scale(&self) -> f32 {
    self.scale.max(Self::MIN_SCALE)
  }

  /// Converts a window-coordinate position to points.
  pub(crate) fn to_points(self, x: f32, y: f32) -> egui::Pos2 {
    let factor: f32 = self.pixel_density / self.get_scale();

    egui::pos2(x * factor, y * factor)
  }
}
