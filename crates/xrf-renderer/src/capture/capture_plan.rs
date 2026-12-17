use xrf_error::XrfResult;
use xrf_renderer_contract::{RenderCapture, RenderMapCapture, RenderObjectCapture, RenderTextureFiltering};

use crate::capture::capture_shot::CaptureShot;
use crate::capture::map::map_tile_plan::MapTilePlan;
use crate::capture::object::object_shot::ObjectShot;

/// What a capture draws: a view metered until its exposure settles, or a framing view its one shot is fitted by; then
/// each of its shots in order, the exposure held for all of them.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct CapturePlan {
  pub shots: Vec<CaptureShot>,
  /// The framing view of an object, whose shot is planned once it is read back (`CapturePlan::frame`).
  pub framing: Option<ObjectShot>,
  /// The view its exposure is metered over, none for an object, which holds its own.
  pub meter: Option<CaptureShot>,
  /// Frames metered before the first shot.
  pub meter_frames: u32,
  /// Frames each shot is drawn from where it stands before the one kept.
  pub settle_frames: u32,
  /// How an object's textures are sampled; `None` for a map's, sampled as its viewport's are.
  pub texture_filtering: Option<RenderTextureFiltering>,
}

impl CapturePlan {
  /// Frames a map meters its whole area, as long as a fast adaptation takes to settle.
  pub(crate) const MAP_METER_FRAMES: u32 = 60;

  /// A level map's tiles, row by row from its top left, after a view of the whole area.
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

  /// An object's picture, after a view of its whole sphere it is fitted by.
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

  /// Plans the shot its framing view is for, from what that `framed`; nothing for a plan without one.
  ///
  /// # Errors
  ///
  /// Returns an error where the framing view showed nothing.
  pub(crate) fn frame(&mut self, framed: &RenderCapture) -> XrfResult {
    if let Some(framing) = self.framing.take() {
      self.shots.push(CaptureShot::Object(framing.fit(framed)?));
    }

    Ok(())
  }

  /// How many shots it draws, one still to be framed among them.
  pub(crate) fn get_shot_count(&self) -> u32 {
    self.shots.len() as u32 + u32::from(self.framing.is_some())
  }
}
