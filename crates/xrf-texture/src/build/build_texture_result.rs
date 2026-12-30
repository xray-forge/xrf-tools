use std::path::PathBuf;

use crate::bump::GenerateBumpResult;

/// Result of a texture build.
#[derive(Clone, Debug, PartialEq)]
pub struct BuildTextureResult {
  pub destination: PathBuf,
  /// Width of the source, which for a cube is the strip of its faces.
  pub width: u32,
  pub height: u32,
  /// Number of levels written, base included.
  pub mipmap_levels: u32,
  /// Bump pair built, with its companion and gloss verdict; `None` for a single texture.
  pub bump: Option<GenerateBumpResult>,
}
