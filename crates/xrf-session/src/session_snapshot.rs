use std::ops::Deref;
use std::sync::Arc;

use serde::Serialize;
use xrf_vfs::{XrayInputRecord, XrayRevision};

use crate::session_derived::SessionDerived;
use crate::session_id::SessionId;
use crate::session_parts::SessionParts;

/// Immutable value under the id of the opening that produced it; a held snapshot survives closing the session.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SessionSnapshot<T> {
  pub session_id: SessionId,
  /// Project revision the value was derived at.
  pub revision: XrayRevision,
  /// Value, shared with later snapshots while its inputs stay current. Specta gets it as `T`, because it cannot expand
  /// a generic `Arc<T>`.
  #[cfg_attr(feature = "typescript-bindings", specta(type = T))]
  pub value: Arc<T>,
  /// Inputs read to derive the value; empty when reads were not recorded.
  #[serde(skip)]
  #[cfg_attr(feature = "typescript-bindings", specta(skip))]
  pub inputs: XrayInputRecord,
  /// Parts derived from the value on first request; later snapshots carry those whose inputs stay current.
  #[serde(skip)]
  #[cfg_attr(feature = "typescript-bindings", specta(skip))]
  pub parts: SessionParts,
}

impl<T> SessionSnapshot<T> {
  /// Creates a snapshot of `value` with no inputs or parts.
  pub fn new(session_id: SessionId, value: T) -> Self {
    Self {
      session_id,
      revision: XrayRevision::MOUNTED,
      value: Arc::new(value),
      inputs: XrayInputRecord::new(),
      parts: SessionParts::new(),
    }
  }

  /// Wraps the result of `describe`, usually a wire descriptor, with this snapshot's id and revision.
  pub fn map<U>(&self, describe: impl FnOnce(&T) -> U) -> SessionSnapshot<U> {
    self.answer(describe(&self.value))
  }

  /// Wraps `value` with this snapshot's id and revision, so the receiver can detect a stale answer.
  pub fn answer<U>(&self, value: U) -> SessionSnapshot<U> {
    SessionSnapshot {
      revision: self.revision,
      ..SessionSnapshot::new(self.session_id, value)
    }
  }

  /// Returns the snapshot to publish at `revision`: the same id, with the derived value, inputs and parts.
  pub fn with_derived(&self, revision: XrayRevision, derived: SessionDerived<T>) -> Self {
    Self {
      session_id: self.session_id,
      revision,
      value: Arc::new(derived.value),
      inputs: derived.inputs,
      parts: derived.parts,
    }
  }
}

impl<T> Deref for SessionSnapshot<T> {
  type Target = T;

  fn deref(&self) -> &T {
    &self.value
  }
}
