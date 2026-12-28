use xray_level::{LevelHomFile, LevelSomFile};

/// Occluder files of a build, each `None` where the scene has no such occluder.
#[derive(Debug, Default, PartialEq)]
pub(crate) struct LevelBuildOccluderFiles {
  /// `level.hom`, the occluders of the view.
  pub(crate) hom: Option<LevelHomFile>,
  /// `level.som`, the occluders of sound.
  pub(crate) som: Option<LevelSomFile>,
}
