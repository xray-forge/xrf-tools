use xrf_math::Vector3d;

/// Node as xrAI works on it (`vertex`, `xrAI/compiler.h`), with links by node index in `build.aimap`'s order.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct AiVertex {
  /// Left, forward, right, back; [`Self::NO_LINK`] for none.
  pub links: [u32; 4],
  pub normal: Vector3d,
  pub position: Vector3d,
  /// Cover from 1.5 m up, 0 to 1.
  pub high_cover: [f32; 4],
  /// Cover from 0.6 m up, 0 to 1.
  pub low_cover: [f32; 4],
}

impl AiVertex {
  /// xrAI's `InvalidNode`, the widest value of a three-byte link.
  pub(crate) const NO_LINK: u32 = (1 << 24) - 1;
}
