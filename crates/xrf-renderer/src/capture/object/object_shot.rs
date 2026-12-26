use std::time::Duration;

use xrf_error::{XrfError, XrfResult};
use xrf_math::glam;
use xrf_math::glam::{Mat4, UVec2, Vec3};
use xrf_renderer_contract::{
  CameraView, RENDER_OBJECT_MOST_FIELD_OF_VIEW, RENDER_OBJECT_MOST_PIXELS, RENDER_OBJECT_MOST_SUPERSAMPLING,
  RenderCapture, RenderObjectCapture, RenderObjectLight,
};

use crate::capture::object::object_frame::ObjectFrame;
use crate::capture::object::object_picture::ObjectPicture;

/// View of an object: its framing view, which holds the whole sphere, or its picture, cut out of the framing view.
///
/// The viewer stands in the same place for both, so the crop does not change the perspective.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ObjectShot {
  pub(crate) capture: RenderObjectCapture,
  /// Drawn width and height in pixels.
  pub(crate) drawn: (u32, u32),
  pub(crate) frame: ObjectFrame,
}

impl ObjectShot {
  /// Side of the framing view in pixels, about a five hundredth of the object per pixel.
  pub(crate) const FRAMING_PIXELS: u32 = 1024;

  /// Validates the object's sphere, its rotation and the viewer's lens.
  ///
  /// # Errors
  ///
  /// Returns an error for a sphere, angle or lens that shows nothing.
  pub(crate) fn require_viewer(capture: &RenderObjectCapture) -> XrfResult {
    let RenderObjectCapture {
      center,
      radius,
      yaw,
      pitch,
      roll,
      field_of_view,
      ..
    } = *capture;

    if !Vec3::from(center).is_finite() || !radius.is_finite() || radius <= 0.0 {
      return Err(XrfError::invalid(format!(
        "An object's picture needs the sphere holding it, not one of {radius} m about {center:?}"
      )));
    }

    if ![yaw, pitch, roll].iter().all(|angle| angle.is_finite()) {
      return Err(XrfError::invalid(format!(
        "An object is turned by degrees, not by {yaw}, {pitch} and {roll}"
      )));
    }

    if !(0.0..=RENDER_OBJECT_MOST_FIELD_OF_VIEW).contains(&field_of_view) {
      return Err(XrfError::invalid(format!(
        "An object's lens spans 0 to {RENDER_OBJECT_MOST_FIELD_OF_VIEW} degrees, not {field_of_view}"
      )));
    }

    Ok(())
  }

  /// Creates a view of the object's whole sphere for a viewport of `drawn` pixels, seen as in its picture.
  pub(crate) fn new_live(capture: RenderObjectCapture, drawn: (u32, u32)) -> Self {
    Self {
      capture,
      drawn,
      frame: ObjectFrame::around(UVec2::from(drawn)),
    }
  }

  /// Creates the framing view of an object, for a device whose textures are at most `most_texture` pixels a side.
  ///
  /// # Errors
  ///
  /// Returns an error for a sphere, lens, time, margin, size or supersampling that cannot be drawn.
  pub(crate) fn new_framing(capture: RenderObjectCapture, most_texture: u32) -> XrfResult<Self> {
    let RenderObjectCapture {
      time,
      width,
      height,
      margin,
      supersampling,
      ..
    } = capture;

    Self::require_viewer(&capture)?;

    if Duration::try_from_secs_f32(time).is_err() {
      return Err(XrfError::invalid(format!(
        "An object's animations have no moment {time} seconds in"
      )));
    }

    if !(0.0..0.5).contains(&margin) {
      return Err(XrfError::invalid(format!(
        "An object's margin is a share of its picture under a half, not {margin}"
      )));
    }

    if [width, height]
      .iter()
      .any(|side| *side == 0 || *side > RENDER_OBJECT_MOST_PIXELS)
    {
      return Err(XrfError::invalid(format!(
        "An object's picture must be 1 to {RENDER_OBJECT_MOST_PIXELS} pixels a side, not {width} by {height}"
      )));
    }

    if supersampling == 0 || supersampling > RENDER_OBJECT_MOST_SUPERSAMPLING {
      return Err(XrfError::invalid(format!(
        "An object is drawn 1 to {RENDER_OBJECT_MOST_SUPERSAMPLING} times over, not {supersampling}"
      )));
    }

    if width.max(height) * supersampling > most_texture {
      return Err(XrfError::invalid(format!(
        "A picture drawn {supersampling} times over takes {} pixels, past the {most_texture} the GPU draws",
        width.max(height) * supersampling
      )));
    }

    Ok(Self {
      capture,
      drawn: (Self::FRAMING_PIXELS, Self::FRAMING_PIXELS),
      frame: ObjectFrame::WHOLE,
    })
  }

  /// Creates the object's picture, cropped to what its framing view shows.
  ///
  /// # Errors
  ///
  /// Returns an error when the framing view shows nothing.
  pub(crate) fn fit(&self, framed: &RenderCapture) -> XrfResult<Self> {
    let RenderObjectCapture {
      width,
      height,
      margin,
      supersampling,
      ..
    } = self.capture;
    let (least, most): (UVec2, UVec2) = ObjectPicture::find_seen(framed)
      .ok_or_else(|| XrfError::invalid("The object shows nothing from where its picture is taken"))?;

    Ok(Self {
      capture: self.capture,
      drawn: (width * supersampling, height * supersampling),
      frame: ObjectFrame::fit(least, most, Self::FRAMING_PIXELS, UVec2::new(width, height), margin),
    })
  }

  /// Returns the drawn width and height in pixels.
  pub fn get_drawn_size(&self) -> (u32, u32) {
    self.drawn
  }

  /// Returns the view in renderer space.
  pub fn get_view(&self) -> CameraView {
    let RenderObjectCapture {
      center,
      radius,
      field_of_view,
      ..
    } = self.capture;
    let center: Vec3 = Vec3::from(center);
    let [_, up, toward]: [Vec3; 3] = Self::get_axes(&self.capture);
    // Distance at which the lens's cone touches the sphere; with parallel rays any distance in front of it works.
    let distance: f32 = if field_of_view > 0.0 {
      radius / (field_of_view.to_radians() * 0.5).sin()
    } else {
      radius * 2.0
    };
    let position: Vec3 = center + toward * distance;
    let view: Mat4 = glam::camera::rh::view::look_at_mat4(position, center, up);
    let (near, far): (f32, f32) = (distance - radius, distance + radius);
    let whole: CameraView = if field_of_view > 0.0 {
      CameraView::new(position, view, field_of_view, 1.0, near, far)
    } else {
      CameraView::new_orthographic(position, view, (radius, radius), near, far)
    };

    whole.narrow_to(self.frame.center, self.frame.size)
  }

  /// Returns the fixed animation time of the scene.
  pub(crate) fn get_time(&self) -> Duration {
    Duration::try_from_secs_f32(self.capture.time).unwrap_or_default()
  }

  /// Returns the direction a `light` of `capture` travels, in renderer space.
  pub(crate) fn get_light_direction(capture: &RenderObjectCapture, light: &RenderObjectLight) -> Vec3 {
    let [right, up, toward]: [Vec3; 3] = Self::get_axes(capture);
    let (sin, cos): (f32, f32) = light.angle.to_radians().sin_cos();
    let (raised, flat): (f32, f32) = light.elevation.to_radians().sin_cos();

    -((right * cos + up * sin) * flat + toward * raised).normalize()
  }

  /// Returns the picture's right and up axes and the direction towards the viewer, in renderer space.
  fn get_axes(capture: &RenderObjectCapture) -> [Vec3; 3] {
    let (yaw_sin, yaw_cos): (f32, f32) = capture.yaw.to_radians().sin_cos();
    let (pitch_sin, pitch_cos): (f32, f32) = capture.pitch.to_radians().sin_cos();
    let (roll_sin, roll_cos): (f32, f32) = capture.roll.to_radians().sin_cos();
    let toward: Vec3 = Vec3::new(pitch_cos * yaw_sin, pitch_sin, pitch_cos * yaw_cos);
    let level: Vec3 = Vec3::new(yaw_cos, 0.0, -yaw_sin);
    let upright: Vec3 = toward.cross(level);

    // The camera rolls opposite to the object's rotation.
    [
      level * roll_cos - upright * roll_sin,
      level * roll_sin + upright * roll_cos,
      toward,
    ]
  }
}
