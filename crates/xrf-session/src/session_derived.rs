use xrf_vfs::XrayInputRecord;

use crate::session_parts::SessionParts;

/// Value a session host derived again after its inputs changed.
pub struct SessionDerived<T> {
  pub value: T,
  /// Inputs the derivation read.
  pub inputs: XrayInputRecord,
  /// Parts the derivation built along the way.
  pub parts: SessionParts,
}

impl<T> SessionDerived<T> {
  /// Creates a value derived from `inputs`, with no parts.
  pub fn new(value: T, inputs: XrayInputRecord) -> Self {
    Self {
      value,
      inputs,
      parts: SessionParts::new(),
    }
  }
}
