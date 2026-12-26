use xrf_math::glam::Vec4;

/// Place and shape of the level surface.
///
/// `window` holds its centre in `x` and `z`, its half width and the height it is seen from. `shape` holds its side in
/// texels, its depth in metres and the side of a puddle site cell in metres.
#[derive(Clone, Copy, Debug)]
pub(crate) struct SurfaceWindow {
  pub window: Vec4,
  pub shape: Vec4,
}
