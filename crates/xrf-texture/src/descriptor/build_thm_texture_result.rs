use crate::build::BuildTextureResult;
use crate::descriptor::build_thm_texture_omission::BuildThmTextureOmission;

/// Result of a texture build from a descriptor.
#[derive(Clone, Debug, PartialEq)]
pub struct BuildThmTextureResult {
  /// Texture or bump pair written; its size is the source's, from which the descriptor's own is refreshed.
  pub texture: BuildTextureResult,
  /// Fields the descriptor sets that the build did not apply; they are not failures.
  pub omissions: Vec<BuildThmTextureOmission>,
}
