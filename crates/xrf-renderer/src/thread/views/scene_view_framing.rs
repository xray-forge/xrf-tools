use std::sync::Arc;

use xrf_renderer_contract::{
  CameraJumps, CameraView, RenderLevelWeather, RenderLighting, RenderRect, RenderSelection, RenderViewOptions,
};

use crate::viewport::viewport_overlays::ViewportOverlays;

/// Camera, sizes and lighting that one view of a scene is drawn with this frame, for a viewport's own view or its
/// capture.
pub(crate) struct SceneViewFraming<'a> {
  /// Unjittered camera, and the first-person lens's vertical field of view in degrees, `None` for a view without
  /// first-person objects.
  pub view: CameraView,
  pub first_person: Option<f32>,
  /// Camera jumps, across which no motion is measured; a capture's camera never jumps.
  pub jumps: CameraJumps,
  /// Fade to black while the camera's host covers a jump (`CameraFrame::fade`); a capture's camera never fades.
  pub fade: f32,
  /// Whole output rectangle, and the sizes the view is resolved and drawn at.
  pub rect: RenderRect,
  pub resolved: (u32, u32),
  pub drawn: RenderRect,
  pub options: &'a RenderViewOptions,
  pub lighting: &'a RenderLighting,
  /// Number of cuts to another lighting so far (`RenderViewFrame::lighting_cuts`); a capture's never changes.
  pub lighting_cuts: u64,
  pub weather: Option<&'a Arc<RenderLevelWeather>>,
  /// Overlays and the level selection; `None` for a capture.
  pub overlays: Option<&'a ViewportOverlays>,
  pub selection: Option<&'a RenderSelection>,
  /// Speed of the weather's clock relative to real time.
  pub weather_rate: f32,
}
