/// Window the layer draws over this frame: drawable size in device pixels, device pixels per egui point, and device
/// pixels per window coordinate unit, which mouse positions use.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DeveloperView {
  pub width: u32,
  pub height: u32,
  pub scale: f32,
  pub pixel_density: f32,
}

impl DeveloperView {
  /// Minimum layout scale, so windows reporting zero still lay out.
  const MIN_SCALE: f32 = 0.5;

  /// Returns device pixels per point, at least `MIN_SCALE`.
  pub(crate) fn get_scale(&self) -> f32 {
    self.scale.max(Self::MIN_SCALE)
  }

  /// Converts a window-coordinate position to points.
  pub(crate) fn to_points(self, x: f32, y: f32) -> egui::Pos2 {
    let factor: f32 = self.pixel_density / self.get_scale();

    egui::pos2(x * factor, y * factor)
  }
}
