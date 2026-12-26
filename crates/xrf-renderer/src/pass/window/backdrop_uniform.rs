use bytemuck::{Pod, Zeroable};
use xrf_math::glam::Vec4;
use xrf_renderer_contract::{RenderPageBackdrop, RenderPagePlane};
use xrf_renderer_core::ShaderStruct;

/// Backdrop of the page, WGSL's `Backdrop` in `frame/backdrop.wgsl`.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Pod, Zeroable, ShaderStruct)]
#[shader(name = "Backdrop")]
#[expect(clippy::use_self, reason = "an array length in a field cannot name `Self`")]
pub(crate) struct BackdropUniform {
  /// First and last colours of the gradient, premultiplied by alpha as CSS interpolates them.
  pub first: Vec4,
  pub last: Vec4,
  /// Box of the gradient in window pixels: left, top, width and height.
  pub rect: Vec4,
  /// Direction of the gradient line in window pixels, `y` down, then its length; zero length paints no gradient.
  pub line: Vec4,
  /// Colour of each plane, sRGB from 0 to 1, then 1 in `w` where the gradient covers it.
  pub colors: [Vec4; BackdropUniform::PLANES],
  /// Box of each plane, laid out as `rect`; the first fills the window, and an empty one paints nothing.
  pub boxes: [Vec4; BackdropUniform::PLANES],
  /// Corner radii of each plane in window pixels: top left, top right, bottom right, bottom left.
  pub radii: [Vec4; BackdropUniform::PLANES],
}

impl BackdropUniform {
  /// Planes `frame/backdrop.wgsl` has room for. A page with more keeps its outermost and innermost ones, which are the
  /// ones visible around a viewport.
  pub(crate) const PLANES: usize = 4;

  pub(crate) fn new(backdrop: &RenderPageBackdrop) -> Self {
    let mut uniform: Self = Self::default();

    if let Some(gradient) = backdrop
      .gradient
      .filter(|gradient| gradient.rect.width > 0 && gradient.rect.height > 0)
    {
      let (width, height): (f32, f32) = (gradient.rect.width as f32, gradient.rect.height as f32);
      let (sin, cos): (f32, f32) = gradient.angle.to_radians().sin_cos();
      // CSS's gradient line runs through the box's centre at the angle, as long as the box's projection onto it.
      let length: f32 = (width * sin).abs() + (height * cos).abs();
      let premultiplied = |[r, g, b, a]: [f32; 4]| Vec4::new(r * a, g * a, b * a, a);

      uniform.first = premultiplied(gradient.from);
      uniform.last = premultiplied(gradient.to);
      uniform.rect = Vec4::new(gradient.rect.x as f32, gradient.rect.y as f32, width, height);
      uniform.line = Vec4::new(sin, -cos, length, 0.0);
    }

    let planes: &[RenderPagePlane] = &backdrop.planes;
    let skipped: usize = planes.len().saturating_sub(Self::PLANES);
    let kept = planes.iter().take(1).chain(planes.iter().skip(1 + skipped));

    for (index, plane) in kept.enumerate() {
      let (color, rect) = (plane.color, plane.rect);
      let has_gradient: bool = plane.has_gradient && uniform.line.z > 0.0;

      uniform.colors[index] = Vec4::new(
        f32::from(color.r) / 255.0,
        f32::from(color.g) / 255.0,
        f32::from(color.b) / 255.0,
        if has_gradient { 1.0 } else { 0.0 },
      );

      if rect.width > 0 && rect.height > 0 {
        uniform.boxes[index] = Vec4::new(rect.x as f32, rect.y as f32, rect.width as f32, rect.height as f32);
        uniform.radii[index] = Vec4::from_array(plane.radii).max(Vec4::ZERO);
      }
    }

    uniform
  }

  /// Returns the window's clear colour: the first plane's, or black when the page paints none.
  pub(crate) fn get_clear(&self) -> wgpu::Color {
    let [r, g, b, _] = self.colors[0].to_array();

    wgpu::Color {
      r: f64::from(r),
      g: f64::from(g),
      b: f64::from(b),
      a: 1.0,
    }
  }

  /// Returns whether the clear alone paints the backdrop: one plane and no gradient over it.
  pub(crate) fn is_flat(&self) -> bool {
    self.colors[0].w == 0.0 && self.boxes[1..].iter().all(|it| it.z <= 0.0 || it.w <= 0.0)
  }
}
