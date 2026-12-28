use serde::{Deserialize, Serialize};
use xray_level::{BuildAimapFile, BuildCformFile, BuildPrjFile, LevelLightsFile};

use crate::ai::ai_map_covers::AiMapCovers;
use crate::detail::detail_step::DetailStep;

/// Step of a level's compile, in run order.
///
/// The steps port xrLC's geometry phases, xrLC's light phases, xrDO_Light and xrAI `-f`. The geometry step bakes the
/// light in its own pass, because the lightmap pages decide the visuals.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum LevelCompileStep {
  Geometry,
  Light,
  Details,
  Ai,
}

impl LevelCompileStep {
  /// Every step, in run order.
  pub const ALL: [Self; 4] = [Self::Geometry, Self::Light, Self::Details, Self::Ai];

  /// Returns the command line name: `geometry`, `light`, `details` or `ai`.
  pub fn get_name(self) -> &'static str {
    match self {
      Self::Geometry => "geometry",
      Self::Light => "light",
      Self::Details => "details",
      Self::Ai => "ai",
    }
  }

  /// Returns the step with the given [`Self::get_name`], or `None` for an unknown name.
  pub fn from_name(name: &str) -> Option<Self> {
    Self::ALL.into_iter().find(|step| step.get_name() == name)
  }

  /// Returns the step that must run in the same compile: the light cannot be added to geometry already written.
  pub(crate) fn get_companion(self) -> Option<Self> {
    match self {
      Self::Light => Some(Self::Geometry),
      Self::Geometry | Self::Details | Self::Ai => None,
    }
  }

  /// Returns the files of the level's directory the step reads, including those the geometry step writes.
  pub fn get_inputs(self, ai_covers: AiMapCovers) -> &'static [&'static str] {
    match (self, ai_covers) {
      (Self::Geometry | Self::Light, _) => &[BuildPrjFile::FILE_NAME],
      (Self::Details, _) => &[
        BuildPrjFile::FILE_NAME,
        DetailStep::SOURCE,
        BuildCformFile::FILE_NAME,
        LevelLightsFile::FILE_NAME,
      ],
      (Self::Ai, AiMapCovers::Full) => &[
        BuildPrjFile::FILE_NAME,
        BuildAimapFile::FILE_NAME,
        BuildCformFile::FILE_NAME,
      ],
      (Self::Ai, AiMapCovers::None) => &[BuildAimapFile::FILE_NAME],
    }
  }

  /// Returns whether the step reads the textures of `build.prj`, and so needs a `.thm` for each; false only for an AI
  /// map with no covers.
  pub(crate) fn is_reading_textures(self, ai_covers: AiMapCovers) -> bool {
    matches!(self, Self::Geometry | Self::Light) || self.is_tracing(ai_covers)
  }

  /// Returns whether the step traces rays: the light, the details, and an AI map with full covers.
  pub(crate) fn is_tracing(self, ai_covers: AiMapCovers) -> bool {
    match self {
      Self::Geometry => false,
      Self::Light | Self::Details => true,
      Self::Ai => ai_covers == AiMapCovers::Full,
    }
  }

  /// Returns whether the step reads `shaders_xrlc.xr`: the geometry for its face flags, and every tracing step.
  pub(crate) fn is_reading_library(self, ai_covers: AiMapCovers) -> bool {
    self == Self::Geometry || self.is_tracing(ai_covers)
  }
}
