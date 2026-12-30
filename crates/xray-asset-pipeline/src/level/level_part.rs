use xray_level::{BuildAimapFile, BuildCformFile, BuildPrjFile, LevelLightsFile};
use xray_level_compiler::{AiMapCovers, LevelCompileStep};
use xray_level_rawdata::LevelBuildDetails;
use xrf_vfs::XrayLogicalPath;

use crate::record::RecordPath;

/// Smallest part of a level that a compile rebuilds alone, split as the SDK's compilers are: the build of the scene,
/// then the compile steps, in the order they settle.
///
/// Each part reads what earlier parts handed on. A part with unchanged inputs is left as it was, so an edit that does
/// not change `build.prj` bakes no light.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum LevelPart {
  /// Build of the scene into `build.prj` and the other files the steps read, and the level files that no step writes.
  Build,
  /// Geometry and its light, as xrLC compiles them.
  Geometry,
  /// Light of the details, as xrDO_Light compiles it; only for a scene with details.
  Details,
  /// AI map, as xrAI compiles it; only for a scene with one.
  Ai,
}

impl LevelPart {
  /// Geometry that the AI map's covers are traced through, which decides what its part reads.
  pub(crate) const AI_COVERS: AiMapCovers = AiMapCovers::Full;

  /// Returns the part's name, as in the record.
  pub(crate) const fn as_str(self) -> &'static str {
    match self {
      Self::Build => "level-build",
      Self::Geometry => "level-geometry",
      Self::Details => "level-details",
      Self::Ai => "level-ai",
    }
  }

  /// Returns the version of the part's output, raised whenever the same inputs give another result.
  pub(crate) const fn get_version(self) -> u32 {
    match self {
      Self::Build | Self::Geometry | Self::Details | Self::Ai => 1,
    }
  }

  /// Returns the record key of the part of `level`.
  pub(crate) fn get_key(self, level: &XrayLogicalPath) -> String {
    format!("{}:{}", self.as_str(), RecordPath::from(level))
  }

  /// Returns the compile steps that the part runs; empty for the build.
  pub(crate) const fn get_steps(self) -> &'static [LevelCompileStep] {
    match self {
      Self::Build => &[],
      Self::Geometry => &[LevelCompileStep::Geometry, LevelCompileStep::Light],
      Self::Details => &[LevelCompileStep::Details],
      Self::Ai => &[LevelCompileStep::Ai],
    }
  }

  /// Returns the names of the files the part reads that an earlier part made.
  pub(crate) fn get_inputs(self) -> Vec<&'static str> {
    let mut inputs: Vec<&'static str> = Vec::new();

    for step in self.get_steps() {
      for input in step.get_inputs(Self::AI_COVERS) {
        if !inputs.contains(input) {
          inputs.push(input);
        }
      }
    }

    inputs
  }

  /// Finds the part that makes the input `name`.
  pub(crate) fn find_maker(name: &str) -> Option<Self> {
    match name {
      BuildPrjFile::FILE_NAME | BuildAimapFile::FILE_NAME | LevelBuildDetails::FILE_NAME => Some(Self::Build),
      BuildCformFile::FILE_NAME | LevelLightsFile::FILE_NAME => Some(Self::Geometry),
      _ => None,
    }
  }

  /// Returns whether the part's file `name` is read only by later parts, so it goes to the store and not into the
  /// gamedata. The build's own `build.cform` is not handed on, since later steps read the one that the geometry writes.
  pub(crate) fn is_handed_on(self, name: &str) -> bool {
    matches!(
      (self, name),
      (
        Self::Build,
        BuildPrjFile::FILE_NAME | BuildAimapFile::FILE_NAME | LevelBuildDetails::FILE_NAME
      ) | (Self::Geometry, BuildCformFile::FILE_NAME)
    )
  }

  /// Returns whether a level has the part, where `handed` tells which files its build handed on. Details and the AI map
  /// exist only when the scene has them.
  pub(crate) fn is_of(self, handed: impl Fn(&str) -> bool) -> bool {
    match self {
      Self::Build | Self::Geometry => true,
      Self::Details => handed(LevelBuildDetails::FILE_NAME),
      Self::Ai => handed(BuildAimapFile::FILE_NAME),
    }
  }
}
