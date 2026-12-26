use serde::Serialize;
use xrf_collections::BTreeSet;
use xrf_texture::TextureAlbedo;

/// Base texture of the level's albedo-writing surfaces, with its measured albedo.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct AlbedoTexture {
  /// Name in the shader table.
  pub reference: String,
  /// Logical path of the file it resolved to, beside the level or in the shared tree.
  pub file: Option<String>,
  /// Shaders that draw it.
  pub shaders: BTreeSet<String>,
  /// Alpha test of its surfaces, or `None` for opaque ones.
  pub alpha_reference: Option<u8>,
  /// Whether a terrain class lays detail textures over it, which makes it a colour map rather than one material.
  pub is_terrain: bool,
  #[serde(flatten)]
  pub outcome: AlbedoOutcome,
}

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

impl AlbedoTexture {
  /// Returns the measured albedo, if the texture was measured.
  pub(crate) fn get_albedo(&self) -> Option<&TextureAlbedo> {
    match &self.outcome {
      AlbedoOutcome::Measured { albedo } => Some(albedo),
      _ => None,
    }
  }
}
