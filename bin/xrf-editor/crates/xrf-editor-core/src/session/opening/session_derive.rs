use crate::assets::AssetMountState;
use crate::session::{SessionDerived, SessionSnapshot};
use crate::tauri_result::TauriResult;

/// Function that derives a session's value again from the snapshot it replaces, reading through the asset state.
pub(crate) type SessionDerive<T> =
  dyn Fn(&SessionSnapshot<T>, &AssetMountState) -> TauriResult<SessionDerived<T>> + Send + Sync;
