use crate::mount::{XrayMountId, XrayMountPlan, XraySkippedMount};
use crate::search::{XrayLookupScope, XraySearchPath};
use crate::vfs::XrayVfs;

/// Declared search path, not yet mounted.
#[derive(Clone, Debug)]
pub(crate) struct PlannedSearchPath {
  pub(crate) label: String,
  pub(crate) plan: XrayMountPlan,
  /// Named root that does not exist, reported as skipped.
  pub(crate) missing: Option<XraySkippedMount>,
}

impl PlannedSearchPath {
  pub(crate) fn new(label: impl Into<String>, plan: XrayMountPlan) -> Self {
    Self {
      label: label.into(),
      plan,
      missing: None,
    }
  }

  /// Creates the search path over the mounts of this declaration, with every source that could not be opened.
  pub(crate) fn to_step(&self, vfs: &XrayVfs, mounts: Vec<XrayMountId>) -> XraySearchPath {
    let mut skipped: Vec<XraySkippedMount> = vfs.list_skipped_mounts_of(&self.plan);

    skipped.extend(self.missing.iter().cloned());

    XraySearchPath::planned(&self.label, XrayLookupScope::only(mounts), skipped)
  }
}
