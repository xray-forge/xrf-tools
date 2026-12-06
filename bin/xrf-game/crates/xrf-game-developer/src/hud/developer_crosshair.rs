/// A wire crosshair as X-Ray's `CHUDCrosshair` draws it: four one-pixel arms from `radius` out to `radius + length`
/// around the view's centre and a one-pixel dot at it, both measured as shares of the window's width.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DeveloperCrosshair {
  /// Gap from the centre to each arm's inner end.
  pub radius: f32,
  /// Each arm's length.
  pub length: f32,
  /// Unmultiplied RGBA colour.
  pub color: [u8; 4],
}
