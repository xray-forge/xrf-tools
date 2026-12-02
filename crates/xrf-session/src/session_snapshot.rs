use std::ops::Deref;
use std::sync::Arc;

use serde::Serialize;
use xrf_vfs::{XrayInputRecord, XrayRevision};

use crate::session_derived::SessionDerived;
use crate::session_id::SessionId;
use crate::session_parts::SessionParts;

/// An immutable value addressed by the opening that produced it; a held snapshot survives close.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SessionSnapshot<T> {
  pub session_id: SessionId,
  /// Project revision the snapshot is current at.
  pub revision: XrayRevision,
  /// Shared with later snapshots while its inputs stay current, so unrelated commits copy nothing.
  // Written as the value itself, and described so: Specta cannot expand a generic `Arc<T>`.
  #[cfg_attr(feature = "typescript-bindings", specta(type = T))]
  pub value: Arc<T>,
  /// Inputs the open read to derive the value; empty when reads were not recorded.
  #[serde(skip)]
  #[cfg_attr(feature = "typescript-bindings", specta(skip))]
  pub inputs: XrayInputRecord,
  /// Parts derived from the value, built on first request and dropped with the snapshot. Later snapshots carry those
  /// whose inputs stay current.
  #[serde(skip)]
  #[cfg_attr(feature = "typescript-bindings", specta(skip))]
  pub parts: SessionParts,
}

impl<T> SessionSnapshot<T> {
  /// Creates the snapshot of `value` opened by `session_id`, with no inputs or parts.
  pub fn new(session_id: SessionId, value: T) -> Self {
    Self {
      session_id,
      revision: XrayRevision::MOUNTED,
      value: Arc::new(value),
      inputs: XrayInputRecord::new(),
      parts: SessionParts::new(),
    }
  }

  /// Projects a value into its wire descriptor while retaining the identity and revision of the snapshot.
  pub fn map<U>(&self, describe: impl FnOnce(&T) -> U) -> SessionSnapshot<U> {
    self.answer(describe(&self.value))
  }

  /// Wraps `value` with this snapshot's identity and revision, so the receiver can detect a stale answer.
  pub fn answer<U>(&self, value: U) -> SessionSnapshot<U> {
    SessionSnapshot {
      revision: self.revision,
      ..SessionSnapshot::new(self.session_id, value)
    }
  }

  /// Returns the snapshot a derivation publishes at `revision`: same identity, the derived value, and only the parts it
  /// read.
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
