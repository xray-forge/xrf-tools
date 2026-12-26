use serde::Serialize;
use xrf_vfs::XrayResolution;

use crate::material::XrayBumpFallback;

/// Result of binding a material's bump pair, following `Texture.cpp`.
///
/// The variants are ordered from best to worst, and a pair has the worse outcome of its two inputs: a real bump with a
/// dummy companion is `Dummy`.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum XrayBumpOutcome {
  /// No usable declaration: the flat shader variant is used and no bump texture is bound.
  Flat,
  /// Both textures the declaration names were found.
  Bumped,
  /// At least one input is the engine's flat dummy, because a file whose name contains `_bump` is missing.
  ///
  /// The surface looks flat but still pays for the bump shader, and the engine logs `! Fallback to default bump map`.
  Dummy,
  /// At least one input is missing and its name lacks `_bump`, so it has no dummy: `ed\ed_not_existing_texture` is
  /// bound, or nothing when that is missing too.
  Missing,
}

impl XrayBumpOutcome {
  /// Returns the outcome of one input.
  pub fn of_input(resolution: &XrayResolution) -> Self {
    match resolution {
      XrayResolution::Resolved { .. } => Self::Bumped,
      XrayResolution::Substituted { fallback, .. }
        if XrayBumpFallback::of_reference(fallback).is_some_and(XrayBumpFallback::is_dummy) =>
      {
        Self::Dummy
      }
      XrayResolution::Substituted { .. }
      | XrayResolution::Missing { .. }
      | XrayResolution::NoScope
      | XrayResolution::Rejected { .. } => Self::Missing,
    }
  }

  /// Returns the outcome of a pair, the worse of its two inputs.
  pub fn of_pair(bump: &XrayResolution, companion: &XrayResolution) -> Self {
    Self::of_input(bump).max(Self::of_input(companion))
  }

  /// Returns whether the bump shader variant is used, whatever is bound to it.
  pub fn is_bump_path(self) -> bool {
    self != Self::Flat
  }

  /// Returns whether the engine draws something other than the declared bump.
  pub fn is_degraded(self) -> bool {
    matches!(self, Self::Dummy | Self::Missing)
  }
}
