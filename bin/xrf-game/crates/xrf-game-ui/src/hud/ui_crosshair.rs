/// Wire crosshair like X-Ray's `CHUDCrosshair`: four one-pixel arms around a one-pixel dot at the view's centre.
///
/// The arms reach from `radius` to `radius + length`, both as shares of the window's width.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct UiCrosshair {
  /// Gap from the centre to each arm's inner end.
  pub radius: f32,
  /// Length of each arm.
  pub length: f32,
  /// Unmultiplied RGBA colour.
  pub color: [u8; 4],
}
