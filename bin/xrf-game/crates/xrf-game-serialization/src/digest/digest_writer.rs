use crate::digest::state_hasher::StateHasher;
use crate::reference::state_key::StateKey;
use crate::serialize::state_writer::StateWriter;

/// Writes values in order into a [`StateHasher`], ignoring names and shape.
///
/// The encoding is fixed: little-endian integers, lengths as `u64`, floats by their bits with one canonical NaN, and
/// `bool` and variant tags as one byte. Text and sequences start with their length, fixed arrays do not, and a key is
/// its name's hash. Any change to it breaks the digests of existing recordings.
#[derive(Debug)]
pub struct DigestWriter<'a> {
  hasher: &'a mut StateHasher,
}

impl<'a> DigestWriter<'a> {
  pub fn new(hasher: &'a mut StateHasher) -> Self {
    Self { hasher }
  }
}

impl StateWriter for DigestWriter<'_> {
  fn is_digest(&self) -> bool {
    true
  }

  fn write_u8(&mut self, value: u8) {
    self.hasher.write_bytes(&value.to_le_bytes());
  }

  fn write_u16(&mut self, value: u16) {
    self.hasher.write_bytes(&value.to_le_bytes());
  }

  fn write_u32(&mut self, value: u32) {
    self.hasher.write_bytes(&value.to_le_bytes());
  }

  fn write_u64(&mut self, value: u64) {
    self.hasher.write_bytes(&value.to_le_bytes());
  }

  fn write_i8(&mut self, value: i8) {
    self.hasher.write_bytes(&value.to_le_bytes());
  }

  fn write_i16(&mut self, value: i16) {
    self.hasher.write_bytes(&value.to_le_bytes());
  }

  fn write_i32(&mut self, value: i32) {
    self.hasher.write_bytes(&value.to_le_bytes());
  }

  fn write_i64(&mut self, value: i64) {
    self.hasher.write_bytes(&value.to_le_bytes());
  }

  fn write_length(&mut self, value: usize) {
    self.hasher.write_length(value);
  }

  fn write_bool(&mut self, value: bool) {
    self.hasher.write_tag(u8::from(value));
  }

  fn write_f32(&mut self, value: f32) {
    let value: f32 = if value.is_nan() { f32::NAN } else { value };

    self.write_u32(value.to_bits());
  }

  fn write_f64(&mut self, value: f64) {
    let value: f64 = if value.is_nan() { f64::NAN } else { value };

    self.write_u64(value.to_bits());
  }

  fn write_str(&mut self, value: &str) {
    self.write_bytes(value.as_bytes());
  }

  fn write_bytes(&mut self, value: &[u8]) {
    self.hasher.write_length(value.len());
    self.hasher.write_bytes(value);
  }

  fn write_key(&mut self, _space: &'static str, key: StateKey) {
    self.write_u64(key.get_digest());
  }

  fn begin_struct(&mut self) {}

  fn write_field(&mut self, _name: &'static str) {}

  fn end_struct(&mut self) {}

  fn begin_sequence(&mut self, length: usize) {
    self.hasher.write_length(length);
  }

  fn end_sequence(&mut self) {}

  fn begin_array(&mut self, _length: usize) {}

  fn end_array(&mut self) {}

  fn begin_variant(&mut self, _name: &'static str, tag: u8) {
    self.hasher.write_tag(tag);
  }

  fn end_variant(&mut self) {}
}
