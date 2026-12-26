use crate::scene::level::page::helpers::gpu::helper_buffer::HelperBuffer;

/// Draws of one part of a view's helpers: two vertices a wire segment, one instance an icon; `None` when empty.
#[derive(Clone, Copy, Default)]
pub(crate) struct HelperPartDraws<'a> {
  pub wires: Option<&'a HelperBuffer>,
  pub icons: Option<&'a HelperBuffer>,
}
