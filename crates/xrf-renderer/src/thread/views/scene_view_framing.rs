use std::sync::Arc;

use xrf_renderer_contract::{
  CameraJumps, CameraView, RenderLevelWeather, RenderLighting, RenderRect, RenderSelection, RenderViewOptions,
};

use crate::viewport::viewport_overlays::ViewportOverlays;

/// What one view of a scene is drawn through this frame: a viewport's own, or a level map's tile in its place.
pub(crate) struct SceneViewFraming<'a> {
  /// Its camera, unjittered, and the first-person lens's vertical field of view in degrees, none for a view drawing no
  /// first-person place.
  pub view: CameraView,
  pub first_person: Option<f32>,
  /// The jumps its camera made, which no motion is measured across; a capture's own camera never jumps.
  pub jumps: CameraJumps,
  /// How far its frame fades to black as its camera's host covers a jump (`CameraFrame::fade`); a capture's own camera
  /// never fades.
  pub fade: f32,
  /// The whole rectangle it is resolved over, and the sizes it is resolved and drawn at.
  pub rect: RenderRect,
  pub resolved: (u32, u32),
  pub drawn: RenderRect,
  pub options: &'a RenderViewOptions,
  pub lighting: &'a RenderLighting,
  /// How often that lighting cut to another (`RenderViewFrame::lighting_cuts`); a capture's own never does.
  pub lighting_cuts: u64,
  pub weather: Option<&'a Arc<RenderLevelWeather>>,
  /// What it draws over its frame, and what of its level is selected; none for a map's tile.
  pub overlays: Option<&'a ViewportOverlays>,
  pub selection: Option<&'a RenderSelection>,
  /// How fast the weather's clock runs against real time.
  pub weather_rate: f32,
}
