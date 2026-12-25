use xrf_collections::HashMap;
use xrf_error::{XrfError, XrfResult};

use crate::archived::state_writer::StateWriter;
use crate::encoding::state_varint::StateVarint;
use crate::encoding::state_wire::StateWire;
use crate::reference::state_key::StateKey;
use crate::reference::state_keys::StateKeys;

/// A save's writing: a name table, then the value, each field under a header naming it by its index in the table and
/// how its value is framed ([`StateWire`]). Integers are varints, signed ones zigzagged; floats their bits; text,
/// bytes, structs, sequences and variants a varint byte length then their bytes, so a reader skips what it does not
/// know. Keys of game data and variant names go through the name table too, so each is written once however often it
/// is referred to.
pub struct StateEncoder<'a> {
  keys: &'a StateKeys<'a>,
  indexes: HashMap<&'a str, u64>,
  names: Vec<&'a str>,
  /// The value's bytes, then one buffer per struct, sequence or variant being written, framed when it ends.
  frames: Vec<Vec<u8>>,
  spare: Vec<Vec<u8>>,
  /// The name index of the field whose value is written next.
  field: Option<u64>,
  /// The first reference a key space could not name, kept so writing goes on and its end refuses.
  error: Option<XrfError>,
}

impl<'a> StateEncoder<'a> {
  /// A writing whose references to game data are named through `keys`.
  pub fn new(keys: &'a StateKeys<'a>) -> Self {
    Self {
      keys,
      indexes: HashMap::default(),
      names: Vec::new(),
      frames: vec![Vec::new()],
      spare: Vec::new(),
      field: None,
      error: None,
    }
  }

  /// Returns the save's bytes: the name table, then the value written.
  ///
  /// # Errors
  ///
  /// When a reference to game data had no key in its space.
  pub fn finish(mut self) -> XrfResult<Vec<u8>> {
    if let Some(error) = self.error.take() {
      return Err(error);
    }

    let value: Vec<u8> = self.frames.swap_remove(0);
    let mut bytes: Vec<u8> = Vec::with_capacity(value.len() + 16 * self.names.len());

    StateVarint::write(&mut bytes, self.names.len() as u64);

    for name in &self.names {
      StateVarint::write(&mut bytes, name.len() as u64);
      bytes.extend_from_slice(name.as_bytes());
    }

    bytes.extend_from_slice(&value);

    Ok(bytes)
  }

  fn intern(&mut self, name: &'a str) -> u64 {
    if let Some(&index) = self.indexes.get(name) {
      return index;
    }

    let index: u64 = self.names.len() as u64;

    self.names.push(name);
    self.indexes.insert(name, index);

    index
  }

  fn get_frame(&mut self) -> &mut Vec<u8> {
    // The value's own buffer is never taken before `finish`.
    let last: usize = self.frames.len() - 1;

    &mut self.frames[last]
  }

  /// Writes the pending field's header, if a field's value comes next.
  fn write_header(&mut self, wire: StateWire) {
    if let Some(field) = self.field.take() {
      let header: u64 = (field << StateWire::BITS) | wire.get_number();

      StateVarint::write(self.get_frame(), header);
    }
  }

  fn write_varint(&mut self, value: u64) {
    self.write_header(StateWire::Varint);
    StateVarint::write(self.get_frame(), value);
  }

  fn write_signed(&mut self, value: i64) {
    self.write_varint(StateVarint::zigzag(value));
  }

  fn begin_frame(&mut self) {
    self.write_header(StateWire::Delimited);

    let frame: Vec<u8> = self.spare.pop().unwrap_or_default();

    self.frames.push(frame);
  }

  fn end_frame(&mut self) {
    let Some(mut frame) = self.frames.pop() else {
      return;
    };
    let parent: &mut Vec<u8> = self.get_frame();

    StateVarint::write(parent, frame.len() as u64);
    parent.extend_from_slice(&frame);
    frame.clear();
    self.spare.push(frame);
  }
}

impl StateWriter for StateEncoder<'_> {
  fn is_digest(&self) -> bool {
    false
  }

  fn write_u8(&mut self, value: u8) {
    self.write_varint(u64::from(value));
  }

  fn write_u16(&mut self, value: u16) {
    self.write_varint(u64::from(value));
  }

  fn write_u32(&mut self, value: u32) {
    self.write_varint(u64::from(value));
  }

  fn write_u64(&mut self, value: u64) {
    self.write_varint(value);
  }

  fn write_i8(&mut self, value: i8) {
    self.write_signed(i64::from(value));
  }

  fn write_i16(&mut self, value: i16) {
    self.write_signed(i64::from(value));
  }

  fn write_i32(&mut self, value: i32) {
    self.write_signed(i64::from(value));
  }

  fn write_i64(&mut self, value: i64) {
    self.write_signed(value);
  }

  fn write_length(&mut self, value: usize) {
    self.write_varint(value as u64);
  }

  fn write_bool(&mut self, value: bool) {
    self.write_varint(u64::from(value));
  }

  fn write_f32(&mut self, value: f32) {
    let value: f32 = if value.is_nan() { f32::NAN } else { value };

    self.write_header(StateWire::Fixed32);
    self.get_frame().extend_from_slice(&value.to_bits().to_le_bytes());
  }

  fn write_f64(&mut self, value: f64) {
    let value: f64 = if value.is_nan() { f64::NAN } else { value };

    self.write_header(StateWire::Fixed64);
    self.get_frame().extend_from_slice(&value.to_bits().to_le_bytes());
  }

  fn write_str(&mut self, value: &str) {
    self.write_bytes(value.as_bytes());
  }

  fn write_bytes(&mut self, value: &[u8]) {
    self.write_header(StateWire::Delimited);

    let frame: &mut Vec<u8> = self.get_frame();

    StateVarint::write(frame, value.len() as u64);
    frame.extend_from_slice(value);
  }

  fn write_key(&mut self, space: &'static str, key: StateKey) {
    let name: u64 = match self.keys.find_key(space, key.get_index()) {
      Ok(key) => self.intern(key),
      Err(error) => {
        self.error.get_or_insert(error);

        0
      }
    };

    self.write_varint(name);
  }

  fn begin_struct(&mut self) {
    self.begin_frame();
  }

  fn write_field(&mut self, name: &'static str) {
    self.field = Some(self.intern(name));
  }

  fn end_struct(&mut self) {
    self.end_frame();
  }

  fn begin_sequence(&mut self, length: usize) {
    self.begin_frame();
    StateVarint::write(self.get_frame(), length as u64);
  }

  fn end_sequence(&mut self) {
    self.end_frame();
  }

  fn begin_array(&mut self, length: usize) {
    self.begin_sequence(length);
  }

  fn end_array(&mut self) {
    self.end_frame();
  }

  fn begin_variant(&mut self, name: &'static str, _tag: u8) {
    let name: u64 = self.intern(name);

    self.begin_frame();
    StateVarint::write(self.get_frame(), name);
  }

  fn end_variant(&mut self) {
    self.end_frame();
  }
}
