use serde::Serialize;

use crate::describe::detail::archive_detail_model::ArchiveDetailModel;

/// One object of a level's detail library, with the amount planted.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ArchiveDetailEntry {
  /// Position in the library, stored in six bits of a slot.
  pub index: u32,
  /// Number of slot corners in the whole grid that plant this object.
  pub planted_corners: u64,
  pub model: ArchiveDetailModel,
}
