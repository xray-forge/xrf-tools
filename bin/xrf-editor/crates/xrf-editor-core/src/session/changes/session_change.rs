use serde::Serialize;
use xrf_vfs::XrayRevision;

use crate::session::{SessionId, SessionRootChange};

/// Effect of one change on one open session.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SessionChange {
  pub session_id: SessionId,
  /// Revision of the session's snapshot: the change's when the session moved, its previous one when it could not.
  pub revision: XrayRevision,
  pub root: SessionRootChange,
  /// Sorted names of the parts the session dropped, which a subscriber must fetch again. They were built from a changed
  /// file or from the replaced value.
  pub stale_parts: Vec<&'static str>,
  /// Whether a view drawn from the session must be rebuilt rather than updated: its value was derived again, or a part
  /// named by `Session::with_view_parts` went stale.
  pub is_view_renewed: bool,
}
