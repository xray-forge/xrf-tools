use std::sync::Arc;

use xrf_editor_core::TauriResult;
use xrf_editor_core::content::ContentStore;
use xrf_editor_core::session::{SessionId, SessionOpening, SessionScopes, SessionSnapshot, Sessions};

use crate::draft::EquipmentSheetDraft;

/// Open drafts, each owned by the tool that composed it, and the content store of their images.
pub struct EquipmentSheetDrafts {
  sessions: Sessions<EquipmentSheetDraft>,
  store: ContentStore,
}

impl EquipmentSheetDrafts {
  /// Creates an empty set, named `name` in the log and bound to `scopes`, with images in `store`.
  pub fn new(name: &'static str, scopes: &SessionScopes, store: ContentStore) -> Self {
    Self {
      sessions: Sessions::new(name, scopes),
      store,
    }
  }

  pub fn get_store(&self) -> &ContentStore {
    &self.store
  }

  /// Reserves a draft handle, as [`Sessions::begin_open`].
  ///
  /// # Errors
  ///
  /// Returns the errors of [`Sessions::begin_open`].
  pub fn begin_open(&self, id: SessionId) -> TauriResult<SessionOpening<EquipmentSheetDraft>> {
    self.sessions.begin_open(id)
  }

  /// Returns an open draft, as [`Sessions::require`].
  ///
  /// # Errors
  ///
  /// Returns the errors of [`Sessions::require`].
  pub fn require(&self, id: SessionId) -> TauriResult<Arc<SessionSnapshot<EquipmentSheetDraft>>> {
    self.sessions.require(id)
  }

  /// Closes the drafts `ids`, as [`Sessions::close`].
  pub fn close(&self, ids: &[SessionId]) {
    self.sessions.close(ids);
  }
}
