use serde::Serialize;
use xrf_texture::TextureAlbedo;

/// Outcome of measuring one texture's albedo.
#[derive(Debug, Serialize)]
#[serde(tag = "status", rename_all = "camelCase", rename_all_fields = "camelCase")]
pub(crate) enum AlbedoOutcome {
  Measured {
    albedo: TextureAlbedo,
  },
  /// Texture held by no root, so the renderer binds its replacement.
  Missing,
  Unread {
    reason: String,
  },
  /// Texture whose every texel fails the alpha test.
  Empty,
}
