use xrf_error::{XrfError, XrfResult};
use xrf_renderer_contract::{
  CameraFrame, RENDER_CUBE_MOST_PIXELS, RENDER_CUBE_MOST_SUPERSAMPLING, RenderCapture, RenderCubeCapture,
  RenderMapCapture, RenderObjectCapture,
};

use crate::capture::capture_shot::CaptureShot;
use crate::capture::cube::cube_face::CubeFace;
use crate::capture::map::map_tile_plan::MapTilePlan;
use crate::capture::object::object_shot::ObjectShot;

/// What a capture draws: views metered in turn until their exposure settles, or a framing view its one shot is fitted
/// by; then each of its shots in order, the exposure held for all of them.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct CapturePlan {
  pub shots: Vec<CaptureShot>,
  /// The framing view of an object, whose shot is planned once it is read back (`CapturePlan::frame`).
  pub framing: Option<ObjectShot>,
  /// The views its exposure is metered over, one a frame in turn.
  pub meters: Vec<CaptureShot>,
  /// Frames metered before the first shot.
  pub meter_frames: u32,
  /// Frames each shot is drawn from where it stands before the one kept.
  pub settle_frames: u32,
}

impl CapturePlan {
  /// Frames a map meters its whole area, as long as a fast adaptation takes to settle.
  pub(crate) const MAP_METER_FRAMES: u32 = 60;

  /// Frames a cubemap's faces are metered in turn: forty rounds of six, as long as the slow adaptation over all six
  /// takes to settle.
  pub(crate) const CUBE_METER_FRAMES: u32 = 240;

  /// Pixels a cubemap's face is metered at on a side.
  pub(crate) const CUBE_METER: u32 = 128;

  /// A level map's tiles, row by row from its top left, after a view of the whole area.
  ///
  /// # Errors
  ///
  /// Returns an error where [`MapTilePlan::new`] does.
  pub(crate) fn new_map(capture: RenderMapCapture, most_texture: u32) -> XrfResult<Self> {
    let plan: MapTilePlan = MapTilePlan::new(capture, most_texture)?;

    Ok(Self {
      meters: vec![CaptureShot::Tile(plan.get_meter())],
      shots: plan.tiles.iter().copied().map(CaptureShot::Tile).collect(),
      framing: None,
      meter_frames: Self::MAP_METER_FRAMES,
      settle_frames: capture.settle_frames,
    })
  }

  /// A cubemap's six faces around `camera`, its far plane no farther than `far_limit`, for a device whose textures are
  /// at most `most_texture` pixels a side.
  ///
  /// # Errors
  ///
  /// Returns an error for a face or supersampling past what is drawn.
  pub(crate) fn new_cube(
    capture: RenderCubeCapture,
    camera: &CameraFrame,
    far_limit: f32,
    most_texture: u32,
  ) -> XrfResult<Self> {
    let RenderCubeCapture {
      size,
      supersampling,
      settle_frames,
    } = capture;

    if size == 0 || size > RENDER_CUBE_MOST_PIXELS {
      return Err(XrfError::invalid(format!(
        "A cubemap's face must be 1 to {RENDER_CUBE_MOST_PIXELS} pixels a side, not {size}"
      )));
    }

    if supersampling == 0 || supersampling > RENDER_CUBE_MOST_SUPERSAMPLING {
      return Err(XrfError::invalid(format!(
        "A cubemap is drawn 1 to {RENDER_CUBE_MOST_SUPERSAMPLING} times over, not {supersampling}"
      )));
    }

    if size * supersampling > most_texture {
      return Err(XrfError::invalid(format!(
        "A face drawn {supersampling} times over takes {} pixels, past the {most_texture} the GPU draws",
        size * supersampling
      )));
    }

    let face = |index: usize, size: u32, supersampling: u32| {
      CaptureShot::Face(CubeFace {
        index,
        position: camera.position,
        near: camera.near,
        far: camera.far.min(far_limit).max(camera.near * 2.0),
        size,
        supersampling,
      })
    };

    Ok(Self {
      shots: (0..CubeFace::COUNT)
        .map(|index| face(index, size, supersampling))
        .collect(),
      framing: None,
      meters: (0..CubeFace::COUNT)
        .map(|index| face(index, Self::CUBE_METER.min(size), 1))
        .collect(),
      meter_frames: Self::CUBE_METER_FRAMES,
      settle_frames,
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
      meters: Vec::new(),
      meter_frames: 0,
      settle_frames: capture.settle_frames,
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

  /// The view metered on the `frame`th metering frame.
  pub(crate) fn get_meter(&self, frame: u32) -> Option<CaptureShot> {
    self.meters.get(frame as usize % self.meters.len().max(1)).copied()
  }
}
