use xrf_math::glam::{Mat4, Vec4};
use xrf_renderer_contract::CameraView;
use xrf_renderer_core::ShaderStruct;

/// Settings the lights are binned and lit by, as `shaders/common/light_clusters.wgsl` declares them.
///
/// The clusters slice the view's depth exponentially from the near plane to the far one.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, bytemuck::Pod, bytemuck::Zeroable, ShaderStruct)]
#[shader(name = "Lights")]
pub(crate) struct LightsUniform {
  pub count: u32,
  pub near: f32,
  pub far: f32,
  /// One when the view's rays are parallel, so a cluster's box is as wide at every depth.
  pub is_orthographic: u32,
  /// The projection's `x` and `y` scales and its offsets: clip offsets times `w` in perspective, plain ones for
  /// parallel rays.
  pub projection: Vec4,
}

impl LightsUniform {
  /// Creates the settings for `count` lights seen through `camera`.
  pub(crate) fn new(count: u32, camera: &CameraView) -> Self {
    let projection: Mat4 = camera.projection;
    let is_orthographic: bool = camera.is_orthographic();
    let (near, far): (f32, f32) = camera.get_depth_range();

    Self {
      count,
      near,
      far,
      is_orthographic: u32::from(is_orthographic),
      projection: if is_orthographic {
        Vec4::new(
          projection.x_axis.x,
          projection.y_axis.y,
          -projection.w_axis.x,
          -projection.w_axis.y,
        )
      } else {
        Vec4::new(
          projection.x_axis.x,
          projection.y_axis.y,
          projection.z_axis.x,
          projection.z_axis.y,
        )
      },
    }
  }
}
