use serde::Serialize;
use xrf_vfs::XrayPathCollision;

use crate::browse::subject::ArchiveWorldEntry;

/// Overridden and unreachable copies of a subject's engine paths.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ArchiveOverrideReport {
  /// Engine paths held in more than one copy, winner first, ordered by path.
  pub overridden: Vec<ArchiveWorldEntry>,
  /// Copies no lookup reaches, because another entry of the same source already has their engine path.
  pub unreachable: Vec<XrayPathCollision>,
}
