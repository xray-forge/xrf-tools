use crate::scene::texture::texture_cache::ready_texture::ReadyTexture;

/// Result of a texture load, sent from a loader thread.
pub(super) struct TextureLoad {
  pub(super) slot: u32,
  /// Generation of the slot when the load was requested.
  pub(super) generation: u32,
  /// Staged texture, `None` when its source has no file for it, or the reason it cannot be drawn.
  pub(super) texture: Result<Option<ReadyTexture>, String>,
  /// Stamp of the file it was read from, if it has one.
  pub(super) stamp: Option<u64>,
}
