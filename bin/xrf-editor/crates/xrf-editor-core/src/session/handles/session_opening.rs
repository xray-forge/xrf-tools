use std::sync::Arc;

use xrf_vfs::{XrayInputRecord, XrayRevision, XraySearch};

use crate::assets::AssetMountState;
use crate::session::{SessionDerived, SessionId, SessionParts, SessionSnapshot, Sessions};
use crate::tauri_result::TauriResult;

/// Handle reserved for one open. It is committed once with the value read; dropping it uncommitted releases the handle.
#[must_use = "an opening dropped uncommitted is abandoned"]
pub struct SessionOpening<T: Send + Sync + 'static> {
  sessions: Sessions<T>,
  id: SessionId,
  /// Reservation number in the handle, so giving this opening up never releases a later one.
  token: u64,
  is_settled: bool,
}

impl<T: Send + Sync + 'static> SessionOpening<T> {
  pub(super) fn new(sessions: Sessions<T>, id: SessionId, token: u64) -> Self {
    Self {
      sessions,
      id,
      token,
      is_settled: false,
    }
  }

  /// Returns the handle this opening publishes under.
  pub fn get_id(&self) -> SessionId {
    self.id
  }

  /// Publishes `value` as one with no inputs, which no commit can change.
  ///
  /// # Errors
  ///
  /// Returns an error when the handle was closed while it opened.
  pub fn commit(self, value: T) -> TauriResult<Arc<SessionSnapshot<T>>> {
    self.commit_with(
      value,
      XrayRevision::MOUNTED,
      XrayInputRecord::new(),
      SessionParts::new(),
    )
  }

  /// Publishes the value, inputs and parts read through `search`, at that search's revision, and returns the handle's
  /// current snapshot.
  ///
  /// A change published since the search was taken is applied first, because its fan-out did not see this opening.
  ///
  /// # Errors
  ///
  /// Returns an error when the handle was closed while it opened.
  pub(crate) fn commit_read(
    self,
    read: SessionDerived<T>,
    search: &XraySearch,
    assets: &AssetMountState,
  ) -> TauriResult<Arc<SessionSnapshot<T>>> {
    let sessions: Sessions<T> = self.sessions.clone();
    let opened: Arc<SessionSnapshot<T>> =
      self.commit_with(read.value, search.get_vfs().get_revision(), read.inputs, read.parts)?;

    Ok(sessions.catch_up(opened, assets))
  }

  /// Publishes a test's value at `revision`, without applying later changes.
  ///
  /// # Errors
  ///
  /// Returns an error when the handle was closed while it opened.
  #[cfg(any(test, feature = "fixtures"))]
  pub fn commit_fixture(self, read: SessionDerived<T>, revision: XrayRevision) -> TauriResult<Arc<SessionSnapshot<T>>> {
    self.commit_with(read.value, revision, read.inputs, read.parts)
  }

  fn commit_with(
    mut self,
    value: T,
    revision: XrayRevision,
    inputs: XrayInputRecord,
    parts: SessionParts,
  ) -> TauriResult<Arc<SessionSnapshot<T>>> {
    // Settled even when the commit fails: a handle closed while it opened leaves nothing to abandon.
    self.is_settled = true;
    self.sessions.commit_open_with(self.id, value, revision, inputs, parts)
  }
}

impl<T: Send + Sync + 'static> Drop for SessionOpening<T> {
  fn drop(&mut self) {
    if !self.is_settled {
      self.sessions.abandon(self.id, self.token);
    }
  }
}
