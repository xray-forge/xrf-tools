use crate::scene::texture::loaded_texture::LoadedTexture;

/// A texture loaded for a slot, waiting for a frame's upload budget.
pub(super) struct TextureUpload {
  pub(super) slot: u32,
  /// The slot's generation it was asked under.
  pub(super) generation: u32,
  pub(super) texture: LoadedTexture,
}
