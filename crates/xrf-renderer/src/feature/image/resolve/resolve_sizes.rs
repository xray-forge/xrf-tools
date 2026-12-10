/// A frame's two sizes, in pixels across and down: the targets it is drawn into, and the frame it is resolved to.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct ResolveSizes {
  pub render: (u32, u32),
  pub display: (u32, u32),
}
