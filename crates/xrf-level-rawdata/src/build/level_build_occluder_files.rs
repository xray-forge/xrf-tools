use xrf_level::{LevelHomFile, LevelSomFile};

/// The occluder files of a build, each `None` where the scene places nothing for it.
#[derive(Debug, Default, PartialEq)]
pub(crate) struct LevelBuildOccluderFiles {
  /// `level.hom`, what hides from view.
  pub(crate) hom: Option<LevelHomFile>,
  /// `level.som`, what muffles sound.
  pub(crate) som: Option<LevelSomFile>,
}
