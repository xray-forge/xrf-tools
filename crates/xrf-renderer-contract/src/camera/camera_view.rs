use xrf_math::glam;
use xrf_math::glam::{Mat4, Vec2, Vec3, Vec4};

use crate::camera::camera_frustum::CameraFrustum;

/// Camera position, view and projection of a frame, in renderer space.
#[derive(Clone, Copy, Debug)]
pub struct CameraView {
  pub position: Vec3,
  pub view: Mat4,
  pub projection: Mat4,
}

impl CameraView {
  /// Creates a right-handed perspective view with reversed depth, one at the near plane and zero at the far one.
  ///
  /// Reversed depth keeps the precision of a float depth buffer at long distances.
  pub fn new(position: Vec3, view: Mat4, field_of_view: f32, aspect: f32, near: f32, far: f32) -> Self {
    Self {
      position,
      view,
      // Swapping near and far reverses the depth.
      projection: glam::camera::rh::proj::directx::perspective(field_of_view.to_radians(), aspect.max(1e-6), far, near),
    }
  }

  /// Creates a right-handed orthographic view with reversed depth, reaching `half_size` to either side of its centre.
  pub fn new_orthographic(
    position: Vec3,
    view: Mat4,
    (half_width, half_height): (f32, f32),
    near: f32,
    far: f32,
  ) -> Self {
    Self {
      position,
      view,
      projection: glam::camera::rh::proj::directx::orthographic(
        -half_width,
        half_width,
        -half_height,
        half_height,
        far,
        near,
      ),
    }
  }

  /// Returns whether the lens is orthographic, so its projection leaves `w` unchanged.
  pub fn is_orthographic(&self) -> bool {
    self.projection.w_axis.w == 1.0
  }

  /// Returns the vertical field of view in degrees, or `None` for an orthographic lens.
  pub fn get_field_of_view(&self) -> Option<f32> {
    (!self.is_orthographic()).then(|| (2.0 * (1.0 / self.projection.y_axis.y).atan()).to_degrees())
  }

  /// Returns the tangents of the half field of view, horizontal and vertical, or zero for an orthographic lens.
  pub fn get_lens_tangents(&self) -> Vec2 {
    if self.is_orthographic() {
      return Vec2::ZERO;
    }

    Vec2::new(1.0 / self.projection.x_axis.x, 1.0 / self.projection.y_axis.y)
  }

  /// Returns the width, height and depth of an orthographic lens's box, or `None` for a perspective.
  pub fn get_orthographic_extent(&self) -> Option<Vec3> {
    self.is_orthographic().then(|| {
      let (near, far): (f32, f32) = self.get_depth_range();

      Vec3::new(
        2.0 / self.projection.x_axis.x,
        2.0 / self.projection.y_axis.y,
        far - near,
      )
    })
  }

  /// Returns the view narrowed to a rectangle, with `center` and `size` in normalized device coordinates.
  pub fn narrow_to(&self, center: Vec2, size: Vec2) -> Self {
    let scale: Vec2 = Vec2::new(2.0 / size.x, 2.0 / size.y);
    let narrowing: Mat4 = Mat4::from_cols(
      Vec4::new(scale.x, 0.0, 0.0, 0.0),
      Vec4::new(0.0, scale.y, 0.0, 0.0),
      Vec4::new(0.0, 0.0, 1.0, 0.0),
      Vec4::new(-center.x * scale.x, -center.y * scale.y, 0.0, 1.0),
    );

    Self {
      position: self.position,
      view: self.view,
      projection: narrowing * self.projection,
    }
  }

  /// Returns the view with its samples moved by `offset` pixels, `y` down, on a target of `size` pixels.
  ///
  /// A perspective takes the clip offset in its third column, where it is multiplied by `w`, which is `-z`. An
  /// orthographic lens takes it in its fourth, as its `w` is one.
  pub fn jittered(&self, offset: Vec2, size: Vec2) -> Self {
    let mut projection: Mat4 = self.projection;
    let shift: Vec2 = Vec2::new(2.0 * offset.x / size.x.max(1.0), 2.0 * offset.y / size.y.max(1.0));

    if self.is_orthographic() {
      projection.w_axis.x -= shift.x;
      projection.w_axis.y += shift.y;
    } else {
      projection.z_axis.x += shift.x;
      projection.z_axis.y -= shift.y;
    }

    Self {
      position: self.position,
      view: self.view,
      projection,
    }
  }

  pub fn get_view_projection(&self) -> Mat4 {
    self.projection * self.view
  }

  /// Returns the near and far distances, read back from the reversed depth terms.
  pub fn get_depth_range(&self) -> (f32, f32) {
    let scale: f32 = self.projection.z_axis.z;

    if self.is_orthographic() {
      // Depth is `(far - d) / (far - near)`: a scale of `1 / (far - near)` and an offset of `far` times it.
      let far: f32 = self.projection.w_axis.z / scale;

      return (far - 1.0 / scale, far);
    }

    let far: f32 = self.projection.w_axis.z / scale;

    (scale * far / (1.0 + scale), far)
  }

  /// Returns the view's frustum, to test spheres against.
  pub fn get_frustum(&self) -> CameraFrustum {
    CameraFrustum {
      planes: self.get_planes(),
    }
  }

  /// Returns the direction the camera looks in, in renderer space.
  pub fn get_look(&self) -> Vec3 {
    (-self.view.inverse().z_axis.truncate()).normalize_or_zero()
  }

  /// Returns the view's six planes in renderer space, pointing inwards and normalized so a sphere tests by its radius.
  pub fn get_planes(&self) -> [Vec4; 6] {
    let matrix: Mat4 = self.get_view_projection();
    let rows: [Vec4; 4] = [matrix.row(0), matrix.row(1), matrix.row(2), matrix.row(3)];

    [
      rows[3] + rows[0],
      rows[3] - rows[0],
      rows[3] + rows[1],
      rows[3] - rows[1],
      rows[2],
      rows[3] - rows[2],
    ]
    .map(|plane| plane / plane.truncate().length())
  }
}
