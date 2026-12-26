use xrf_error::XrfResult;

use crate::archived::state_writer::StateWriter;
use crate::encoding::state_reader::StateReader;

/// Part of the game's state, written by one method for both its digest and its save, and read back from a save.
///
/// The digest takes values in order without names ([`crate::DigestWriter`]). A save writes each field under its name
/// ([`crate::StateEncoder`]), so a field added later reads as its default and a removed one is skipped. Derive it with
/// `#[derive(Archived)]`, or implement it by hand when the derive cannot express the type.
pub trait Archived: Sized {
  /// Writes into `writer` every value that the digest or save holds.
  fn write<W: StateWriter>(&self, writer: &mut W);

  /// Reads a value that [`Archived::write`] wrote into a save.
  ///
  /// # Errors
  ///
  /// Returns an error when the bytes do not hold such a value, or when a strict reader finds an unknown or missing
  /// field.
  fn read(reader: &mut StateReader<'_>) -> XrfResult<Self>;
}
