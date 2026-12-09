use crate::mount::{XrayMountId, XrayMountPlan, XraySkippedMount};
use crate::search::{XrayLookupScope, XraySearchPath};
use crate::vfs::XrayVfs;

/// One declared place to search, before it has been mounted.
#[derive(Clone, Debug)]
pub(crate) struct PlannedSearchPath {
  pub(crate) label: String,
  pub(crate) plan: XrayMountPlan,
  /// A root the caller named that is not there, which the search path reports as skipped instead of searching.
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

  /// The search path this declaration mounted as, carrying every source it could not open.
  pub(crate) fn to_step(&self, vfs: &XrayVfs, mounts: Vec<XrayMountId>) -> XraySearchPath {
    let mut skipped: Vec<XraySkippedMount> = vfs.list_skipped_mounts_of(&self.plan);

    skipped.extend(self.missing.iter().cloned());

    XraySearchPath::planned(&self.label, XrayLookupScope::only(mounts), skipped)
  }
}
