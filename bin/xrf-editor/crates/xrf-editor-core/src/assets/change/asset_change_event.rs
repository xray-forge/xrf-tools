use serde::Serialize;
use xrf_vfs::XrayRevision;

use crate::session::SessionChange;

/// Change reported to every subscribed page after a commit, or after a derivation that finished later. It carries the
/// project revision and the open sessions that moved or could not.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AssetChangeEvent {
  pub revision: XrayRevision,
  pub sessions: Vec<SessionChange>,
}
