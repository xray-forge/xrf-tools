use crate::host::level::helpers::render_helper_shape::RenderHelperShape;

/// Level object that the viewer draws a helper for.
#[derive(Clone, Debug, PartialEq)]
pub struct RenderHelperObject {
  /// Id that a pick of the helper returns, numbered by the application.
  pub id: u32,
  /// Kind that switches the helper, a bit below 32 of `RenderHelperOptions::kinds`.
  pub kind: u32,
  /// Colour in sRGB, each channel from 0 to 1.
  pub color: [f32; 3],
  /// Distance from the camera past which the helper fades out, in metres; a selected one never fades.
  pub draw_distance: f32,
  /// `XFORM` of the object in renderer space, column by column.
  pub transform: [f32; 16],
  pub shapes: Vec<RenderHelperShape>,
  /// Name of the object motion that moves it each frame while its axes keep their direction, as for a torrid zone.
  ///
  /// `None` when it stays at `transform`.
  pub motion: Option<String>,
}
