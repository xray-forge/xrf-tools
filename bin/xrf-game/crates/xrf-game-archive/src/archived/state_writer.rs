use crate::reference::state_key::StateKey;

/// What an [`crate::Archived`] value writes into, once for each writing: the digest, which takes values in order and
/// ignores names and shape, or a save, which names each field and frames each nested value so a reader can skip it.
/// Integers keep their width, as the digest hashes them by it; a save writes them as varints.
pub trait StateWriter {
  /// Whether this writing is the digest, which also takes what a load rebuilds rather than reads: indexes and whether a
  /// handle is held.
  fn is_digest(&self) -> bool;

  fn write_u8(&mut self, value: u8);

  fn write_u16(&mut self, value: u16);

  fn write_u32(&mut self, value: u32);

  fn write_u64(&mut self, value: u64);

  fn write_i8(&mut self, value: i8);

  fn write_i16(&mut self, value: i16);

  fn write_i32(&mut self, value: i32);

  fn write_i64(&mut self, value: i64);

  /// Writes a count or length, which the digest takes as a `u64` so it never depends on pointer width.
  fn write_length(&mut self, value: usize);

  fn write_bool(&mut self, value: bool);

  /// Writes the bits of `value`, with every NaN as `f32::NAN`'s.
  fn write_f32(&mut self, value: f32);

  /// Writes the bits of `value`, with every NaN as `f64::NAN`'s.
  fn write_f64(&mut self, value: f64);

  fn write_str(&mut self, value: &str);

  fn write_bytes(&mut self, value: &[u8]);

  /// Writes `key` of the game data's table `space`, which a save names by its text so a table that grew or moved keeps
  /// its meaning; the digest takes what the key digests as.
  fn write_key(&mut self, space: &'static str, key: StateKey);

  /// Starts a struct, whose fields follow each after [`StateWriter::write_field`], up to [`StateWriter::end_struct`].
  fn begin_struct(&mut self);

  /// Names the field whose value is written next.
  fn write_field(&mut self, name: &'static str);

  fn end_struct(&mut self);

  /// Starts `length` items of a list, set or map, each written in order; the digest takes the length first.
  fn begin_sequence(&mut self, length: usize);

  fn end_sequence(&mut self);

  /// Starts the `length` items of a fixed array, whose length the digest leaves to the type.
  fn begin_array(&mut self, length: usize);

  fn end_array(&mut self);

  /// Starts an enum's variant `name`, which a save names and the digest takes by its fixed `tag`, never its declaration
  /// order; its payload, if any, follows up to [`StateWriter::end_variant`].
  fn begin_variant(&mut self, name: &'static str, tag: u8);

  fn end_variant(&mut self);
}
