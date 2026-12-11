use std::path::PathBuf;

use crate::surfaces::level_surfaces::LevelSurfaces;

/// How a level is decompiled, the one set of options every front-end fills; what it is decompiled from is
/// [`LevelDecompileSources`](crate::LevelDecompileSources).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LevelDecompileOptions {
  /// The level's name: its scene's main file is `<name>.level`, its parts are in `<name>/`, its objects under
  /// `levels\<name>\`, and its level options build into and prefix with it.
  pub name: String,
  /// How the static geometry's surfaces are dressed. Inferring reads the level's `level.cform` where the level holds
  /// one, and needs the game material and compiler shader libraries among the sources.
  pub surfaces: LevelSurfaces,
  /// Object library roots whose objects are found placed in the static geometry and among its trees and detail
  /// models, and whose surfaces' pairings of engine and compiler shaders break ties between compiler shaders that fit.
  pub libraries: Vec<PathBuf>,
}

impl LevelDecompileOptions {
  /// The options of a decompile of the level `name`, taking everything else by default: surfaces inferred, no
  /// library named.
  pub fn new(name: impl Into<String>) -> Self {
    Self {
      name: name.into(),
      surfaces: LevelSurfaces::default(),
      libraries: Vec::new(),
    }
  }
}
