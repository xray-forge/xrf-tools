use xrf_error::XrfResult;
use xrf_renderer_contract::{RenderCapture, RenderMapCapture, RenderObjectCapture, RenderTextureFiltering};

use crate::capture::capture_shot::CaptureShot;
use crate::capture::map::map_tile_plan::MapTilePlan;
use crate::capture::object::object_shot::ObjectShot;

/// Shots of a capture and the view drawn before them: a metering view for a map, a framing view for an object.
///
/// The exposure is held for all shots.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct CapturePlan {
  pub shots: Vec<CaptureShot>,
  /// Framing view of an object, taken by [`Self::frame`] once it is read back.
  pub framing: Option<ObjectShot>,
  /// View that meters the exposure; `None` for an object, whose exposure is fixed.
  pub meter: Option<CaptureShot>,
  /// Frames metered before the first shot.
  pub meter_frames: u32,
  /// Frames each shot is drawn from its view, the last of which is kept.
  pub settle_frames: u32,
  /// Texture filtering of an object's capture; `None` for a map, which uses the viewport's.
  pub texture_filtering: Option<RenderTextureFiltering>,
}

impl CapturePlan {
  /// Metering frames of a map, enough for the fast adaptation to settle.
  pub(crate) const MAP_METER_FRAMES: u32 = 60;

  /// Plans a level map: a metering view of the whole area, then its tiles row by row from the top left.
  ///
  /// # Errors
  ///
  /// Returns an error where [`MapTilePlan::new`] does.
  pub(crate) fn new_map(capture: RenderMapCapture, most_texture: u32) -> XrfResult<Self> {
    let plan: MapTilePlan = MapTilePlan::new(capture, most_texture)?;

    Ok(Self {
      meter: Some(CaptureShot::Tile(plan.get_meter())),
      shots: plan.tiles.iter().copied().map(CaptureShot::Tile).collect(),
      framing: None,
      meter_frames: Self::MAP_METER_FRAMES,
      settle_frames: capture.settle_frames,
      texture_filtering: None,
    })
  }

  /// Plans an object's picture, starting with a framing view of its whole sphere.
  ///
  /// # Errors
  ///
  /// Returns an error where [`ObjectShot::new_framing`] does.
  pub(crate) fn new_object(capture: RenderObjectCapture, most_texture: u32) -> XrfResult<Self> {
    Ok(Self {
      shots: Vec::new(),
      framing: Some(ObjectShot::new_framing(capture, most_texture)?),
      meter: None,
      meter_frames: 0,
      settle_frames: capture.settle_frames,
      texture_filtering: Some(capture.texture_filtering),
    })
  }

  /// Plans the object's shot from its framing view `framed`; does nothing for a plan without one.
  ///
  /// # Errors
  ///
  /// Returns an error when the framing view shows nothing.
  pub(crate) fn frame(&mut self, framed: &RenderCapture) -> XrfResult {
    if let Some(framing) = self.framing.take() {
      self.shots.push(CaptureShot::Object(framing.fit(framed)?));
    }

    Ok(())
  }

  /// Returns the number of shots, counting one still to be framed.
  pub(crate) fn get_shot_count(&self) -> u32 {
    self.shots.len() as u32 + u32::from(self.framing.is_some())
  }
}
