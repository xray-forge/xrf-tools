use serde::Serialize;
use xrf_collections::BTreeSet;
use xrf_texture::TextureAlbedo;

use crate::albedo::albedo_outcome::AlbedoOutcome;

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

impl AlbedoTexture {
  /// Returns the measured albedo, if the texture was measured.
  pub(crate) fn get_albedo(&self) -> Option<&TextureAlbedo> {
    match &self.outcome {
      AlbedoOutcome::Measured { albedo } => Some(albedo),
      _ => None,
    }
  }
}
