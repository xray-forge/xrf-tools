use serde::Serialize;

use crate::patch::compare::{ArchivePatchClass, ArchivePatchSide};

/// One added or modified entry of a comparison.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ArchivePatchChange {
  /// Engine name: lower case with `\` separators, as `CLocatorAPI::Register` folds it.
  pub name: String,
  pub class: ArchivePatchClass,
  pub base: Option<ArchivePatchSide>,
  pub target: Option<ArchivePatchSide>,
}

impl ArchivePatchChange {
  /// Creates a change for an entry only the target holds.
  pub(crate) fn added(name: &str, target: ArchivePatchSide) -> Self {
    Self {
      name: name.to_owned(),
      class: ArchivePatchClass::Added,
      base: None,
      target: Some(target),
    }
  }

  /// Creates a change for an entry both sides hold with different payloads.
  pub(crate) fn modified(name: &str, base: ArchivePatchSide, target: ArchivePatchSide) -> Self {
    Self {
      name: name.to_owned(),
      class: ArchivePatchClass::Modified,
      base: Some(base),
      target: Some(target),
    }
  }
}
