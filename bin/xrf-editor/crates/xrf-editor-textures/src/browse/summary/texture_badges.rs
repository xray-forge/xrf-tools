use serde::Serialize;
use xrf_material_xray_import::{XrayBumpOutcome, XrayMaterialDescriptor};

/// Badges of a texture in the tree, read from its descriptor alone.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct TextureBadges {
  /// Whether both halves of the declared bump pair resolve to the declared files.
  pub is_bumped: bool,
  /// Whether the bump shader runs with a dummy or missing half, so the surface differs from the authored one.
  pub is_degraded: bool,
  /// Whether `LoadTHM` skips the whole descriptor, bump declaration included, because of its texture type.
  pub is_engine_skipped: bool,
  /// Whether a detail texture is named and at least one of the two flags enabling it is set.
  pub is_detail_associated: bool,
  /// Whether the `.thm` exists but does not parse.
  pub is_unreadable: bool,
}

impl TextureBadges {
  /// Reads the badges from a material.
  pub(crate) fn of(material: &XrayMaterialDescriptor) -> Self {
    Self {
      is_bumped: material.outcome == XrayBumpOutcome::Bumped,
      is_degraded: material.outcome.is_degraded(),
      is_engine_skipped: material.is_engine_skipped(),
      is_detail_associated: material.is_detail_associated(),
      is_unreadable: material.is_unreadable(),
    }
  }
}
