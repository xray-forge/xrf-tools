use xrf_math::glam::{Mat4, Vec2, Vec4};
use xrf_renderer_contract::{CameraView, RenderCameraSettings};
use xrf_renderer_core::ShaderStruct;

use crate::feature::image::resolve::resolve_sizes::ResolveSizes;

/// Uniform of the camera effects, matching WGSL's `CameraEffects`.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, bytemuck::Pod, bytemuck::Zeroable, ShaderStruct)]
#[shader(name = "CameraEffects")]
pub(crate) struct CameraEffectsUniform {
  /// Shown frame's size in pixels, then its reciprocal.
  pub shown: Vec4,
  /// Drawn frame's size in texels, then its reciprocal.
  pub drawn: Vec4,
  /// Projection terms `z` to `z`, `w` to `z` and `z` to `w`, then one for parallel rays; they convert stored depth to
  /// metres from the camera.
  pub depth: Vec4,
  /// Lens: aperture width and focal length in metres, focus distance in metres, and shown pixels per metre of the
  /// sensor.
  pub lens: Vec4,
  /// Depth of field: largest circle of confusion's radius in shown pixels, one when drawn, and the number of tiles a
  /// circle reaches each way.
  pub focus: Vec4,
  /// Motion blur: share of the frame the shutter is open, longest blur radius in shown pixels, tile size in shown
  /// pixels, and one when drawn.
  pub motion: Vec4,
  /// Tangents of the half view angles across and up, then the strengths of the vignette and the aberration.
  pub optics: Vec4,
}

impl CameraEffectsUniform {
  /// Size of a depth of field tile in shown pixels, eight half-size texels.
  pub(crate) const FOCUS_TILE: u32 = 16;
  /// Size in shown pixels of a block of the first motion reduction; a motion tile is a whole number of blocks.
  pub(crate) const MOTION_BLOCK: u32 = 8;
  /// Largest motion tile in shown pixels, which keeps its reduction short for any blur.
  const MOTION_TILE_MOST: u32 = 128;
  /// Radius of the largest circle of confusion, as a share of the frame's height.
  const FOCUS_RADIUS_SHARE: f32 = 0.02;

  /// Creates the uniform from `settings` for the drawn and shown sizes, through `view`'s lens.
  pub(crate) fn new(
    settings: &RenderCameraSettings,
    view: &CameraView,
    ResolveSizes {
      render: drawn,
      display: shown,
    }: ResolveSizes,
  ) -> Self {
    let projection: Mat4 = view.projection;
    let is_orthographic: bool = view.is_orthographic();
    let tangents: Vec2 = view.get_lens_tangents();
    let height: f32 = shown.1 as f32;
    // Parallel rays have no focal length to blur by.
    let is_focused: bool = settings.is_defocused && !is_orthographic;
    let sensor: f32 = settings.sensor_height * 1e-3;
    let focal: f32 = if is_orthographic {
      0.0
    } else {
      sensor * 0.5 / tangents.y
    };
    let focus_radius: f32 = (height * Self::FOCUS_RADIUS_SHARE).max(1.0);
    let motion_radius: f32 = (height * settings.motion_limit).max(1.0);
    let motion_tile: u32 = Self::get_motion_tile(motion_radius);
    let switch = |is_on: bool, value: f32| if is_on { value } else { 0.0 };

    Self {
      shown: Self::sized(shown),
      drawn: Self::sized(drawn),
      depth: Vec4::new(
        projection.z_axis.z,
        projection.w_axis.z,
        projection.z_axis.w,
        f32::from(u8::from(is_orthographic)),
      ),
      lens: Vec4::new(
        focal / settings.f_stop,
        focal,
        settings.focus_distance.max(focal * 2.0 + 0.01),
        height / sensor,
      ),
      focus: Vec4::new(
        focus_radius,
        f32::from(u8::from(is_focused)),
        focus_radius.div_euclid(Self::FOCUS_TILE as f32) + 1.0,
        0.0,
      ),
      motion: Vec4::new(
        settings.shutter,
        motion_radius.min(motion_tile as f32),
        motion_tile as f32,
        f32::from(u8::from(settings.is_motion_blurred)),
      ),
      optics: Vec4::new(
        tangents.x,
        tangents.y,
        switch(settings.is_vignetted, settings.vignette_strength),
        switch(settings.is_aberrated, settings.aberration_strength),
      ),
    }
  }

  /// Returns whether depth of field is drawn.
  pub(crate) fn is_focused(&self) -> bool {
    self.focus.y > 0.0
  }

  /// Returns whether motion blur is drawn.
  pub(crate) fn is_motion_blurred(&self) -> bool {
    self.motion.w > 0.0
  }

  /// Returns whether the lens darkens or splits the frame.
  pub(crate) fn is_lensed(&self) -> bool {
    self.optics.z > 0.0 || self.optics.w > 0.0
  }

  /// Returns this frame's motion tile size in shown pixels.
  pub(crate) fn get_motion_tile_size(&self) -> u32 {
    self.motion.z as u32
  }

  /// Returns the motion tile size in shown pixels for a blur of at most `radius` shown pixels, in whole blocks.
  fn get_motion_tile(radius: f32) -> u32 {
    let tile: u32 = (radius.ceil() as u32).div_ceil(Self::MOTION_BLOCK) * Self::MOTION_BLOCK;

    tile.clamp(Self::MOTION_BLOCK, Self::MOTION_TILE_MOST)
  }

  fn sized((width, height): (u32, u32)) -> Vec4 {
    let (width, height): (f32, f32) = (width.max(1) as f32, height.max(1) as f32);

    Vec4::new(width, height, 1.0 / width, 1.0 / height)
  }
}
