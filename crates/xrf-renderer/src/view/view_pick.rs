use crate::pass::view::camera_uniform::CameraUniform;

/// Pick readied with a frame: its camera narrowed to the picked texel, the view's bind group layout, and whether it
/// ignores translucent surfaces such as glass.
#[derive(Clone, Copy)]
pub(crate) struct ViewPick<'a> {
  pub camera: &'a CameraUniform,
  pub view_layout: &'a wgpu::BindGroupLayout,
  pub is_through: bool,
}
