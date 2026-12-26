use crate::binding::LtxSectionWrite;

/// Destination an exported record writes its sections into.
///
/// Implemented by [`crate::Ltx`], a config the caller can still change, and [`crate::LtxRecordWriter`], which only
/// appends to the file's text.
pub trait LtxWrite {
  /// Setter of one section's fields.
  type SectionWriter<'a>: LtxSectionWrite
  where
    Self: 'a;

  /// Returns a setter for `section`, created by its first field; an empty name is the root section.
  fn with_section<'a>(&'a mut self, section: &'a str) -> Self::SectionWriter<'a>;
}
