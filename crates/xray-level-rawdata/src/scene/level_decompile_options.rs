use std::path::PathBuf;

use crate::surfaces::level_surfaces::LevelSurfaces;

/// Options of a level decompile; its inputs are [`LevelDecompileSources`](crate::LevelDecompileSources).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LevelDecompileOptions {
  /// Name of the level, which names its main file `<name>.level`, its part directory `<name>/`, its objects' directory
  /// `levels\<name>\`, and the path and prefix in its level options.
  pub name: String,
  /// Source of the static geometry's game materials and compiler shaders.
  ///
  /// Inferring needs the game material and compiler shader libraries among the sources, and applies only to a level
  /// that holds `level.cform`.
  pub surfaces: LevelSurfaces,
  /// Object library roots, whose objects are looked for in the static geometry, trees and detail models.
  ///
  /// The shader pairs of their surfaces also break ties between compiler shaders that fit.
  pub libraries: Vec<PathBuf>,
  /// Whether a detail model that no library object draws comes back as an object of the level, its texture cut from the
  /// level's atlas. Otherwise it is refused.
  pub is_restoring_details: bool,
}

impl LevelDecompileOptions {
  /// Creates options for the level `name` with inferred surfaces, no object library and restored details.
  pub fn new(name: impl Into<String>) -> Self {
    Self {
      name: name.into(),
      surfaces: LevelSurfaces::default(),
      libraries: Vec::new(),
      is_restoring_details: true,
    }
  }
}
