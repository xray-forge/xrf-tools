use xrf_level::{BuildAimapFile, BuildCformFile, BuildPrjFile, LevelLightsFile};
use xrf_level_compiler::{AiMapCovers, LevelCompileStep};
use xrf_level_rawdata::LevelBuildDetails;
use xrf_vfs::XrayLogicalPath;

use crate::record::RecordPath;

/// The least of a level a compile rebuilds at once, split as the SDK's compilers split it: the build of the scene, then
/// the compile steps, each reading what the parts before it handed on. A part whose inputs are as the last compile had
/// them is left as it was, so an edit that leaves `build.prj` alone bakes no light.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum LevelPart {
  /// The scene built into `build.prj` and the other files the steps read, and the level's files no step writes.
  Build,
  /// The geometry and its light, as xrLC compiles them.
  Geometry,
  /// The light of the details, as xrDO_Light; only where the scene has details.
  Details,
  /// The AI map, as xrAI; only where the scene has one.
  Ai,
}

impl LevelPart {
  /// Every part, in the order a compile settles them.
  pub(crate) const ALL: [Self; 4] = [Self::Build, Self::Geometry, Self::Details, Self::Ai];

  /// What the AI map's covers are traced through, which decides what its part reads.
  pub(crate) const AI_COVERS: AiMapCovers = AiMapCovers::Full;

  /// The part's name, as a record's unit carries it.
  pub(crate) const fn as_str(self) -> &'static str {
    match self {
      Self::Build => "level-build",
      Self::Geometry => "level-geometry",
      Self::Details => "level-details",
      Self::Ai => "level-ai",
    }
  }

  /// The version of what the part makes of its inputs, raised with every change of it.
  pub(crate) const fn get_version(self) -> u32 {
    match self {
      Self::Build | Self::Geometry | Self::Details | Self::Ai => 1,
    }
  }

  /// The key a record names the part of `level` by.
  pub(crate) fn get_key(self, level: &XrayLogicalPath) -> String {
    format!("{}:{}", self.as_str(), RecordPath::from(level))
  }

  /// The steps of the level's compile the part runs; the build runs none.
  pub(crate) const fn get_steps(self) -> &'static [LevelCompileStep] {
    match self {
      Self::Build => &[],
      Self::Geometry => &[LevelCompileStep::Geometry, LevelCompileStep::Light],
      Self::Details => &[LevelCompileStep::Details],
      Self::Ai => &[LevelCompileStep::Ai],
    }
  }

  /// The files of the level's directory the part reads that a part before it made, as its steps name them.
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

  /// The part that makes the input `name`.
  pub(crate) fn find_maker(name: &str) -> Option<Self> {
    match name {
      BuildPrjFile::FILE_NAME | BuildAimapFile::FILE_NAME | LevelBuildDetails::FILE_NAME => Some(Self::Build),
      BuildCformFile::FILE_NAME | LevelLightsFile::FILE_NAME => Some(Self::Geometry),
      _ => None,
    }
  }

  /// Whether the part's file `name` is one only later parts read, handed on through the store rather than written into
  /// the gamedata. The build's own `build.cform` is not handed on: the geometry writes the one the later steps read.
  pub(crate) fn is_handed_on(self, name: &str) -> bool {
    matches!(
      (self, name),
      (
        Self::Build,
        BuildPrjFile::FILE_NAME | BuildAimapFile::FILE_NAME | LevelBuildDetails::FILE_NAME
      ) | (Self::Geometry, BuildCformFile::FILE_NAME)
    )
  }

  /// Whether the part is of a level whose build handed on `handed`, by the files' names: the details and the AI map are
  /// only where the scene has them.
  pub(crate) fn is_of(self, handed: impl Fn(&str) -> bool) -> bool {
    match self {
      Self::Build | Self::Geometry => true,
      Self::Details => handed(LevelBuildDetails::FILE_NAME),
      Self::Ai => handed(BuildAimapFile::FILE_NAME),
    }
  }
}
