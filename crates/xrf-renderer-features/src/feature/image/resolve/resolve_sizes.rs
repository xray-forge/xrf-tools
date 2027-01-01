/// Sizes of a frame in pixels: the drawn targets' and the resolved frame's.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct ResolveSizes {
  pub render: (u32, u32),
  pub display: (u32, u32),
}
