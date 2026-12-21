use std::sync::Arc;

use xrf_editor_core::TauriResult;
use xrf_editor_core::content::ContentStore;
use xrf_editor_core::session::{SessionId, SessionOpening, SessionScopes, SessionSnapshot, Sessions};

use crate::draft::EquipmentSheetDraft;

/// The drafts held, each by the tool that made it, and the content store every draft holds its images in.
pub struct EquipmentSheetDrafts {
  sessions: Sessions<EquipmentSheetDraft>,
  store: ContentStore,
}

impl EquipmentSheetDrafts {
  /// None yet, named `name` in the log, bound by `scopes` and holding their images in `store`.
  pub fn new(name: &'static str, scopes: &SessionScopes, store: ContentStore) -> Self {
    Self {
      sessions: Sessions::new(name, scopes),
      store,
    }
  }

  pub fn get_store(&self) -> &ContentStore {
    &self.store
  }

  /// As [`Sessions::begin_open`].
  ///
  /// # Errors
  ///
  /// As [`Sessions::begin_open`].
  pub fn begin_open(&self, id: SessionId) -> TauriResult<SessionOpening<EquipmentSheetDraft>> {
    self.sessions.begin_open(id)
  }

  /// As [`Sessions::require`].
  ///
  /// # Errors
  ///
  /// As [`Sessions::require`].
  pub fn require(&self, id: SessionId) -> TauriResult<Arc<SessionSnapshot<EquipmentSheetDraft>>> {
    self.sessions.require(id)
  }

  /// As [`Sessions::close`].
  pub fn close(&self, ids: &[SessionId]) {
    self.sessions.close(ids);
  }
}
