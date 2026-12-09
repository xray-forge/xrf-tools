use xrf_math::glam::Vec4;
use xrf_renderer_core::{PassParameters, UniformBinding};

// wgpu would read the first field's offset as the second's, and the second's as the first's.
#[derive(PassParameters)]
#[parameters(group = 0)]
struct Swapped {
  #[binding(1)]
  #[uniform]
  late: UniformBinding<Vec4>,
  #[binding(0)]
  #[uniform]
  early: UniformBinding<Vec4>,
}

fn main() {}
