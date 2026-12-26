use std::sync::Arc;

use serde::Serialize;

use crate::session::SessionSnapshot;

/// Answer of a restore command: the snapshot a tool holds, or none.
///
/// Commands return this type because Tauri Specta inlines `Option<SessionSnapshot<T>>` and leaves its `T` unbound,
/// while a named type is referenced with its parameter bound.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Debug, Serialize)]
#[serde(transparent)]
pub struct SessionRestore<T>(pub Option<Arc<SessionSnapshot<T>>>);

impl<T> From<Option<Arc<SessionSnapshot<T>>>> for SessionRestore<T> {
  fn from(restored: Option<Arc<SessionSnapshot<T>>>) -> Self {
    Self(restored)
  }
}

impl<T> From<Option<SessionSnapshot<T>>> for SessionRestore<T> {
  fn from(restored: Option<SessionSnapshot<T>>) -> Self {
    Self(restored.map(Arc::new))
  }
}
