use xrf_error::XrfResult;

use crate::field::chunk_field::ChunkField;
use crate::field::chunk_field_kind::ChunkFieldKind;

/// A run of fields, such as an ini section, that a [`crate::ChunkFieldReplay`] reads values from. The reader names each
/// field's kind, since text does not carry it.
pub trait ChunkFieldSource {
  /// Reads the next field as `kind`.
  ///
  /// # Errors
  ///
  /// Returns an error when no field is left or the next one does not read as `kind`.
  fn read_field(&mut self, kind: ChunkFieldKind) -> XrfResult<ChunkField>;

  /// Returns whether no field is left.
  fn is_ended(&self) -> bool;
}
