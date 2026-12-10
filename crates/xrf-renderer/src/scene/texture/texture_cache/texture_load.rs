use crate::scene::texture::loaded_texture::LoadedTexture;

/// What a texture load came to, sent from a loader thread.
pub(super) struct TextureLoad {
  pub(super) slot: u32,
  /// The slot's generation it was asked under.
  pub(super) generation: u32,
  /// None where its source holds nothing for it, or why it cannot be drawn.
  pub(super) texture: Result<Option<LoadedTexture>, String>,
  /// The stamp of the file it was read from, none where it has none.
  pub(super) stamp: Option<u64>,
}
