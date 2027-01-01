use crate::scene::texture::texture_cache::texture_slot::TextureSlot;

/// Textures that the bindless array binds beside its sampler: the slots allocated so far and the size of each slot's
/// file.
pub(super) struct TextureBindingSource<'a> {
  pub(super) slots: &'a [TextureSlot],
  pub(super) sizes: &'a wgpu::Buffer,
}
