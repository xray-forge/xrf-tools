use std::path::PathBuf;

use crate::build::recipe::build_texture_omission::BuildTextureOmission;
use crate::bump::GenerateBumpResult;

/// Result of a texture build.
#[derive(Clone, Debug, PartialEq)]
pub struct BuildTextureResult {
  pub destination: PathBuf,
  /// Width of the source, from which the descriptor's own size is refreshed.
  pub width: u32,
  pub height: u32,
  /// Number of levels written, base included.
  pub mipmap_levels: u32,
  /// Recipe fields the descriptor sets that the build did not apply; they are not failures.
  pub omissions: Vec<BuildTextureOmission>,
  /// Bump pair built, with its companion and gloss verdict; `None` for any descriptor but a bump's.
  pub bump: Option<GenerateBumpResult>,
}
