use crate::change::XrayChange;
use crate::input::XrayRevision;

/// Changes made by one commit or apply, with the project revision of the snapshot they produced.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct XrayChangeSet {
  revision: XrayRevision,
  changes: Vec<XrayChange>,
}

impl XrayChangeSet {
  pub(crate) fn new(revision: XrayRevision, changes: Vec<XrayChange>) -> Self {
    Self { revision, changes }
  }

  /// Returns the project revision of the snapshot these changes produced.
  pub fn get_revision(&self) -> XrayRevision {
    self.revision
  }

  /// Returns every change, in the order they were made.
  pub fn get_changes(&self) -> &[XrayChange] {
    &self.changes
  }

  pub fn is_empty(&self) -> bool {
    self.changes.is_empty()
  }
}
