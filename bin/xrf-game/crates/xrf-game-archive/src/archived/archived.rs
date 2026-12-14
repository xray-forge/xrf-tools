use xrf_error::XrfResult;

use crate::archived::state_writer::StateWriter;
use crate::encoding::state_reader::StateReader;

/// Game state part written once for its digest and its save, and read back from a save by name. The digest is the
/// writing in order without names ([`crate::DigestWriter`]); a save writes each field under its name
/// ([`crate::StateEncoder`]), so a field added later reads as its default and one removed is skipped. Structs and enums
/// derive it with `#[derive(Archived)]`, which names every field and its kind once; what no derive can say is written
/// by hand, once for both writings.
pub trait Archived: Sized {
  /// Writes every value of `self` that its digest or save holds into `writer`.
  fn write<W: StateWriter>(&self, writer: &mut W);

  /// Reads a value written by [`Archived::write`] into a save.
  ///
  /// # Errors
  ///
  /// When the save's bytes do not hold one, or a strict reader meets a field it does not know or misses one it does.
  fn read(reader: &mut StateReader<'_>) -> XrfResult<Self>;
}
