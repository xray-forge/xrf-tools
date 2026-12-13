use std::collections::BTreeMap;

use crate::archive::digest_writer::DigestWriter;
use crate::archive::state_writer::StateWriter;
use crate::digest::state_hasher::StateHasher;

/// A digest kept for each field apart, by its path of names from the root (`world.stores.movers`), the items of a
/// list, set or map folded into their field's and a variant's payload under its name: two states that digest apart
/// tell which fields they part in. Each value is taken as the digest takes it. Slower than the digest, for a check
/// that already failed to name what to look at.
#[derive(Debug, Default)]
pub struct FieldDigests {
  /// Names from the root to the value written next, an unnamed struct's field as empty until it is named.
  names: Vec<&'static str>,
  /// `names` joined, the key of the value written next.
  path: String,
  digests: BTreeMap<String, StateHasher>,
}

impl FieldDigests {
  /// Returns the paths whose values `self` and `other` took apart, or only one of them took, in path order.
  pub fn find_differences<'a>(&'a self, other: &'a Self) -> Vec<&'a str> {
    let mut paths: Vec<&str> = self
      .digests
      .iter()
      .filter(|(path, digest)| {
        other
          .digests
          .get(*path)
          .is_none_or(|theirs| theirs.get_hash() != digest.get_hash())
      })
      .map(|(path, _)| path.as_str())
      .chain(
        other
          .digests
          .keys()
          .filter(|path| !self.digests.contains_key(*path))
          .map(String::as_str),
      )
      .collect();

    paths.sort_unstable();
    paths
  }

  /// Returns the digest writer of the path written to now.
  fn get_writer(&mut self) -> DigestWriter<'_> {
    if !self.digests.contains_key(&self.path) {
      self.digests.insert(self.path.clone(), StateHasher::default());
    }

    DigestWriter::new(self.digests.get_mut(&self.path).expect("inserted above"))
  }

  /// Joins `names` into `path` after a name changed.
  fn retrace(&mut self) {
    self.path.clear();

    for name in self.names.iter().filter(|name| !name.is_empty()) {
      if !self.path.is_empty() {
        self.path.push('.');
      }

      self.path.push_str(name);
    }
  }
}

impl StateWriter for FieldDigests {
  fn is_digest(&self) -> bool {
    true
  }

  fn write_u8(&mut self, value: u8) {
    self.get_writer().write_u8(value);
  }

  fn write_u16(&mut self, value: u16) {
    self.get_writer().write_u16(value);
  }

  fn write_u32(&mut self, value: u32) {
    self.get_writer().write_u32(value);
  }

  fn write_u64(&mut self, value: u64) {
    self.get_writer().write_u64(value);
  }

  fn write_i8(&mut self, value: i8) {
    self.get_writer().write_i8(value);
  }

  fn write_i16(&mut self, value: i16) {
    self.get_writer().write_i16(value);
  }

  fn write_i32(&mut self, value: i32) {
    self.get_writer().write_i32(value);
  }

  fn write_i64(&mut self, value: i64) {
    self.get_writer().write_i64(value);
  }

  fn write_length(&mut self, value: usize) {
    self.get_writer().write_length(value);
  }

  fn write_bool(&mut self, value: bool) {
    self.get_writer().write_bool(value);
  }

  fn write_f32(&mut self, value: f32) {
    self.get_writer().write_f32(value);
  }

  fn write_f64(&mut self, value: f64) {
    self.get_writer().write_f64(value);
  }

  fn write_str(&mut self, value: &str) {
    self.get_writer().write_str(value);
  }

  fn write_bytes(&mut self, value: &[u8]) {
    self.get_writer().write_bytes(value);
  }

  fn write_key(&mut self, space: &'static str, index: u32) {
    self.get_writer().write_key(space, index);
  }

  fn begin_struct(&mut self) {
    self.names.push("");
  }

  fn write_field(&mut self, name: &'static str) {
    if let Some(last) = self.names.last_mut() {
      *last = name;
    }

    self.retrace();
  }

  fn end_struct(&mut self) {
    self.names.pop();
    self.retrace();
  }

  fn begin_sequence(&mut self, length: usize) {
    self.get_writer().begin_sequence(length);
  }

  fn end_sequence(&mut self) {}

  fn begin_array(&mut self, _length: usize) {}

  fn end_array(&mut self) {}

  fn begin_variant(&mut self, name: &'static str, tag: u8) {
    self.get_writer().begin_variant(name, tag);
    self.names.push(name);
    self.retrace();
  }

  fn end_variant(&mut self) {
    self.names.pop();
    self.retrace();
  }
}
