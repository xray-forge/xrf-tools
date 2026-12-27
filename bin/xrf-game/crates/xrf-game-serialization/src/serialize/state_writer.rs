use crate::reference::state_key::StateKey;

/// Output of an [`crate::StateSerialize`] value: the digest or a save.
///
/// The digest takes values in order and ignores names and shape. A save names each field and frames each nested value
/// so a reader can skip it. Integers keep their width for the digest; a save writes them as varints.
pub trait StateWriter {
  /// Returns whether this is the digest, which also takes the values a load rebuilds instead of reading.
  fn is_digest(&self) -> bool;

  fn write_u8(&mut self, value: u8);

  fn write_u16(&mut self, value: u16);

  fn write_u32(&mut self, value: u32);

  fn write_u64(&mut self, value: u64);

  fn write_i8(&mut self, value: i8);

  fn write_i16(&mut self, value: i16);

  fn write_i32(&mut self, value: i32);

  fn write_i64(&mut self, value: i64);

  /// Writes a count or length, as a `u64` in the digest so it never depends on pointer width.
  fn write_length(&mut self, value: usize);

  fn write_bool(&mut self, value: bool);

  /// Writes the bits of `value`, with every NaN as `f32::NAN`.
  fn write_f32(&mut self, value: f32);

  /// Writes the bits of `value`, with every NaN as `f64::NAN`.
  fn write_f64(&mut self, value: f64);

  fn write_str(&mut self, value: &str);

  fn write_bytes(&mut self, value: &[u8]);

  /// Writes `key`, an entry of the game data table `space`.
  ///
  /// A save writes the entry's name, which stays valid when the table grows or is reordered. The digest takes the key's
  /// own digest.
  fn write_key(&mut self, space: &'static str, key: StateKey);

  /// Starts a struct. Each field's value follows [`StateWriter::write_field`], until [`StateWriter::end_struct`].
  fn begin_struct(&mut self);

  /// Names the field whose value is written next.
  fn write_field(&mut self, name: &'static str);

  fn end_struct(&mut self);

  /// Starts a list, set or map of `length` items, written in order. The digest takes the length first.
  fn begin_sequence(&mut self, length: usize);

  fn end_sequence(&mut self);

  /// Starts a fixed array of `length` items. The digest omits the length, which the type fixes.
  fn begin_array(&mut self, length: usize);

  fn end_array(&mut self);

  /// Starts an enum's variant, whose payload follows until [`StateWriter::end_variant`].
  ///
  /// A save writes `name`. The digest takes the fixed `tag`, never the declaration order.
  fn begin_variant(&mut self, name: &'static str, tag: u8);

  fn end_variant(&mut self);
}
