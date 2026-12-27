use std::any::Any;
use std::sync::Arc;

use xrf_error::{XrfError, XrfResult};

use crate::encoding::state_read_mode::StateReadMode;
use crate::encoding::state_read_note::StateReadNote;
use crate::encoding::state_varint::StateVarint;
use crate::encoding::state_wire::StateWire;
use crate::reference::state_key::StateKey;
use crate::reference::state_keys::StateKeys;
use crate::reference::state_resources::StateResources;
use crate::serialize::state_serialize::StateSerialize;

/// Reads a save written by [`crate::StateEncoder`] back into [`StateSerialize`] values by field name.
///
/// Every length and count is checked against the bytes left before it is used, so a damaged save is refused.
pub struct StateReader<'a> {
  bytes: &'a [u8],
  position: usize,
  names: Vec<&'a str>,
  /// End of each open struct, sequence or variant.
  ends: Vec<usize>,
  /// Framing of the current field's value, checked against the type that reads it.
  wire: Option<StateWire>,
  mode: StateReadMode,
  keys: &'a StateKeys<'a>,
  resources: Option<&'a mut dyn StateResources>,
  notes: Vec<StateReadNote>,
  /// Table and key that a tolerant read just failed to find, so the item holding it can be dropped.
  missing_key: Option<(String, String)>,
}

impl<'a> StateReader<'a> {
  /// Creates a reader of the save `bytes` that finds references to game data through `keys`.
  ///
  /// # Errors
  ///
  /// Returns an error when the name table does not read.
  pub fn new(bytes: &'a [u8], mode: StateReadMode, keys: &'a StateKeys<'a>) -> XrfResult<Self> {
    let mut position: usize = 0;
    let count: u64 = StateVarint::read(bytes, &mut position)?;
    let count: usize = Self::bounded(count, bytes.len() - position, "names")?;
    let mut names: Vec<&'a str> = Vec::with_capacity(count);

    for _ in 0..count {
      let length: u64 = StateVarint::read(bytes, &mut position)?;
      let length: usize = Self::bounded(length, bytes.len() - position, "a name's bytes")?;
      let name: &'a str = std::str::from_utf8(&bytes[position..position + length])
        .map_err(|error| XrfError::serialization(format!("A save's name is not UTF-8: {error}")))?;

      names.push(name);
      position += length;
    }

    Ok(Self {
      bytes,
      position,
      names,
      ends: Vec::new(),
      wire: None,
      mode,
      keys,
      resources: None,
      notes: Vec::new(),
      missing_key: None,
    })
  }

  /// Sets the resources that a load finds by key, such as body models by visual.
  pub fn with_resources(mut self, resources: &'a mut dyn StateResources) -> Self {
    self.resources = Some(resources);
    self
  }

  /// Reads the save's value, which must use every remaining byte.
  ///
  /// # Errors
  ///
  /// Returns an error when the value does not read as a `T` or bytes are left after it.
  pub fn read_whole<T: StateSerialize>(&mut self) -> XrfResult<T> {
    let value: T = T::read(self)?;

    if self.position != self.bytes.len() {
      return Err(XrfError::serialization(format!(
        "A save holds {} bytes after its value",
        self.bytes.len() - self.position
      )));
    }

    Ok(value)
  }

  /// Returns the differences a tolerant reading accepted.
  pub fn get_notes(&self) -> &[StateReadNote] {
    &self.notes
  }

  pub fn read_u8(&mut self) -> XrfResult<u8> {
    let value: u64 = self.read_varint()?;

    Self::narrow(value, "u8")
  }

  pub fn read_u16(&mut self) -> XrfResult<u16> {
    let value: u64 = self.read_varint()?;

    Self::narrow(value, "u16")
  }

  pub fn read_u32(&mut self) -> XrfResult<u32> {
    let value: u64 = self.read_varint()?;

    Self::narrow(value, "u32")
  }

  pub fn read_u64(&mut self) -> XrfResult<u64> {
    self.read_varint()
  }

  pub fn read_i8(&mut self) -> XrfResult<i8> {
    let value: i64 = self.read_signed()?;

    Self::narrow(value, "i8")
  }

  pub fn read_i16(&mut self) -> XrfResult<i16> {
    let value: i64 = self.read_signed()?;

    Self::narrow(value, "i16")
  }

  pub fn read_i32(&mut self) -> XrfResult<i32> {
    let value: i64 = self.read_signed()?;

    Self::narrow(value, "i32")
  }

  pub fn read_i64(&mut self) -> XrfResult<i64> {
    self.read_signed()
  }

  pub fn read_length(&mut self) -> XrfResult<usize> {
    let value: u64 = self.read_varint()?;

    Self::narrow(value, "usize")
  }

  pub fn read_bool(&mut self) -> XrfResult<bool> {
    match self.read_varint()? {
      0 => Ok(false),
      1 => Ok(true),
      other => Err(XrfError::serialization(format!(
        "A save holds {other} where it holds a flag"
      ))),
    }
  }

  pub fn read_f32(&mut self) -> XrfResult<f32> {
    self.expect(StateWire::Fixed32)?;

    let bytes: [u8; 4] = self.take_array()?;

    Ok(f32::from_bits(u32::from_le_bytes(bytes)))
  }

  pub fn read_f64(&mut self) -> XrfResult<f64> {
    self.expect(StateWire::Fixed64)?;

    let bytes: [u8; 8] = self.take_array()?;

    Ok(f64::from_bits(u64::from_le_bytes(bytes)))
  }

  pub fn read_str(&mut self) -> XrfResult<String> {
    let bytes: &'a [u8] = self.read_slice()?;

    String::from_utf8(bytes.to_vec())
      .map_err(|error| XrfError::serialization(format!("A save's text is not UTF-8: {error}")))
  }

  pub fn read_bytes(&mut self) -> XrfResult<Vec<u8>> {
    Ok(self.read_slice()?.to_vec())
  }

  /// Reads a reference to the game data table `space`, saved by key, and finds it in this game's table.
  ///
  /// # Errors
  ///
  /// Returns an error when this game's table has no such key.
  pub fn read_key(&mut self, space: &str) -> XrfResult<StateKey> {
    let key: &'a str = self.read_name()?;

    let index: u32 = self.keys.find_index(space, key).inspect_err(|_| {
      if self.mode == StateReadMode::Tolerant {
        self.missing_key = Some((space.to_owned(), key.to_owned()));
      }
    })?;

    Ok(StateKey::named(index, key))
  }

  /// Reads one item of a list, set or map with `read`.
  ///
  /// A tolerant reader returns `None` for an item that names a missing key, skips the item's bytes and adds a note.
  ///
  /// # Errors
  ///
  /// Returns the error of `read`, except for a missing key under a tolerant reader.
  pub fn read_item<T>(&mut self, read: impl FnOnce(&mut Self) -> XrfResult<T>) -> XrfResult<Option<T>> {
    let depth: usize = self.ends.len();
    let error: XrfError = match read(self) {
      Ok(item) => return Ok(Some(item)),
      Err(error) => error,
    };
    let Some((space, key)) = self.missing_key.take() else {
      return Err(error);
    };

    // The item ends with its outermost open frame, or, without one, with its key.
    if let Some(end) = self.ends.get(depth).copied() {
      self.position = end;
      self.ends.truncate(depth);
    }

    self.wire = None;
    self.notes.push(StateReadNote::Dropped { space, key });

    Ok(None)
  }

  /// Returns the resource of `kind` named `key`, such as a body model by its visual.
  ///
  /// # Errors
  ///
  /// Returns an error when no resources were set, none of `kind` has that key, or the resource is not a `T`.
  pub fn find_resource<T: Any + Send + Sync>(&mut self, kind: &'static str, key: &str) -> XrfResult<Arc<T>> {
    let Some(resources) = self.resources.as_deref_mut() else {
      return Err(XrfError::not_found(format!(
        "No resources are given to read a {kind} '{key}'"
      )));
    };

    resources
      .find(kind, key)?
      .downcast::<T>()
      .map_err(|_| XrfError::internal(format!("The {kind} '{key}' found is not the type its kind names")))
  }

  /// Starts reading a struct, whose fields follow until [`StateReader::read_field`] returns `None`.
  ///
  /// # Errors
  ///
  /// Returns an error when the save has no struct here.
  pub fn begin_struct(&mut self) -> XrfResult<()> {
    self.begin_frame()
  }

  /// Returns the name of the struct's next field, whose value is read next, or `None` after the last.
  ///
  /// # Errors
  ///
  /// Returns an error when the field's header does not read.
  pub fn read_field(&mut self) -> XrfResult<Option<&'a str>> {
    if self.position == self.get_end() {
      return Ok(None);
    }

    let header: u64 = self.read_raw_varint()?;
    let name: &'a str = self.find_name(header >> StateWire::BITS)?;

    self.wire = Some(StateWire::from_number(header & ((1 << StateWire::BITS) - 1))?);

    Ok(Some(name))
  }

  /// Skips the value of the unknown field `field` of `owner`, with a note.
  ///
  /// # Errors
  ///
  /// Returns an error when the reader is strict or the value is not framed correctly.
  pub fn skip_field(&mut self, owner: &'static str, field: &str) -> XrfResult<()> {
    if self.mode == StateReadMode::Strict {
      return Err(XrfError::serialization(format!(
        "{owner}'s field '{field}' in the save is read by nothing"
      )));
    }

    self.notes.push(StateReadNote::Skipped {
      owner,
      field: field.to_owned(),
    });

    match self.wire.take() {
      Some(StateWire::Varint) | None => self.read_raw_varint().map(|_| ()),
      Some(StateWire::Fixed32) => self.take_array::<4>().map(|_| ()),
      Some(StateWire::Fixed64) => self.take_array::<8>().map(|_| ()),
      Some(StateWire::Delimited) => self.read_slice_unchecked().map(|_| ()),
    }
  }

  pub fn end_struct(&mut self) -> XrfResult<()> {
    self.end_frame("struct")
  }

  /// Returns `value`, the field `field` of `owner` as read, or its default with a note when the save lacks it.
  ///
  /// # Errors
  ///
  /// Returns an error when the field is missing and the reader is strict.
  pub fn take_field<T: Default>(&mut self, owner: &'static str, field: &str, value: Option<T>) -> XrfResult<T> {
    match value {
      Some(value) => Ok(value),
      None => self.default_field(owner, field, T::default),
    }
  }

  /// Returns the value of `default` for the missing field `field` of `owner`, with a note.
  ///
  /// # Errors
  ///
  /// Returns an error when the reader is strict.
  pub fn default_field<T>(&mut self, owner: &'static str, field: &str, default: impl FnOnce() -> T) -> XrfResult<T> {
    if self.mode == StateReadMode::Strict {
      return Err(XrfError::serialization(format!(
        "{owner}'s field '{field}' is missing from the save"
      )));
    }

    self.notes.push(StateReadNote::Defaulted {
      owner,
      field: field.to_owned(),
    });

    Ok(default())
  }

  /// Returns the error for the missing field `field` of `owner`, which has no default.
  pub fn refuse_missing(&self, owner: &'static str, field: &str) -> XrfError {
    XrfError::serialization(format!(
      "{owner}'s field '{field}' is missing from the save and has no default"
    ))
  }

  /// Returns the error for a field `field` of `owner` that the save holds twice.
  pub fn refuse_repeated(&self, owner: &'static str, field: &str) -> XrfError {
    XrfError::serialization(format!("{owner}'s field '{field}' is in the save twice"))
  }

  /// Starts reading a list, set or map and returns its item count.
  ///
  /// # Errors
  ///
  /// Returns an error when the save has no sequence here or its count exceeds its bytes.
  pub fn begin_sequence(&mut self) -> XrfResult<usize> {
    self.begin_frame()?;

    let count: u64 = self.read_raw_varint()?;

    // Every value takes at least one byte, so a count above the bytes left means damage.
    Self::bounded(count, self.get_end() - self.position, "items")
  }

  pub fn end_sequence(&mut self) -> XrfResult<()> {
    self.end_frame("sequence")
  }

  /// Starts reading a fixed array of `length` items.
  ///
  /// # Errors
  ///
  /// Returns an error when the save has no array of that length here.
  pub fn begin_array(&mut self, length: usize) -> XrfResult<()> {
    let count: usize = self.begin_sequence()?;

    if count != length {
      return Err(XrfError::serialization(format!(
        "A save holds {count} items where an array takes {length}"
      )));
    }

    Ok(())
  }

  pub fn end_array(&mut self) -> XrfResult<()> {
    self.end_frame("array")
  }

  /// Starts reading an enum and returns its variant's name. The payload, if any, is read next.
  ///
  /// # Errors
  ///
  /// Returns an error when the save has no variant here.
  pub fn begin_variant(&mut self) -> XrfResult<&'a str> {
    self.begin_frame()?;
    self.read_name_unchecked()
  }

  pub fn end_variant(&mut self) -> XrfResult<()> {
    self.end_frame("variant")
  }

  /// Returns the error for an unknown variant `name` of the enum `owner`.
  pub fn refuse_variant(&self, owner: &'static str, name: &str) -> XrfError {
    XrfError::serialization(format!("{owner} has no variant '{name}' to read from the save"))
  }

  fn bounded(count: u64, left: usize, subject: &str) -> XrfResult<usize> {
    usize::try_from(count)
      .ok()
      .filter(|&count| count <= left)
      .ok_or_else(|| XrfError::serialization(format!("A save counts {count} {subject} with {left} bytes left")))
  }

  fn narrow<W: Copy + std::fmt::Display, T: TryFrom<W>>(value: W, kind: &str) -> XrfResult<T> {
    T::try_from(value).map_err(|_| XrfError::serialization(format!("A save holds {value} where it holds a {kind}")))
  }

  fn get_end(&self) -> usize {
    self.ends.last().copied().unwrap_or(self.bytes.len())
  }

  /// Checks the framing of the current field against `wire`. A value nested in another is not checked.
  fn expect(&mut self, wire: StateWire) -> XrfResult<()> {
    match self.wire.take() {
      Some(found) if found != wire => Err(XrfError::serialization(format!(
        "A save frames a field as {found:?} that reads as {wire:?}"
      ))),
      _ => Ok(()),
    }
  }

  fn read_varint(&mut self) -> XrfResult<u64> {
    self.expect(StateWire::Varint)?;
    self.read_raw_varint()
  }

  fn read_signed(&mut self) -> XrfResult<i64> {
    Ok(StateVarint::unzigzag(self.read_varint()?))
  }

  fn read_raw_varint(&mut self) -> XrfResult<u64> {
    let end: usize = self.get_end();

    StateVarint::read(&self.bytes[..end], &mut self.position)
  }

  fn take_array<const N: usize>(&mut self) -> XrfResult<[u8; N]> {
    let end: usize = self.get_end();
    let bytes: [u8; N] = self
      .bytes
      .get(self.position..end)
      .and_then(|left| left.first_chunk::<N>())
      .copied()
      .ok_or_else(|| XrfError::serialization(format!("A save ends inside a {N}-byte value")))?;

    self.position += N;

    Ok(bytes)
  }

  fn read_slice(&mut self) -> XrfResult<&'a [u8]> {
    self.expect(StateWire::Delimited)?;
    self.read_slice_unchecked()
  }

  fn read_slice_unchecked(&mut self) -> XrfResult<&'a [u8]> {
    let length: u64 = self.read_raw_varint()?;
    let length: usize = Self::bounded(length, self.get_end() - self.position, "bytes")?;
    let bytes: &'a [u8] = &self.bytes[self.position..self.position + length];

    self.position += length;

    Ok(bytes)
  }

  fn find_name(&self, index: u64) -> XrfResult<&'a str> {
    usize::try_from(index)
      .ok()
      .and_then(|index| self.names.get(index))
      .copied()
      .ok_or_else(|| XrfError::serialization(format!("A save names {index}, past its name table")))
  }

  fn read_name(&mut self) -> XrfResult<&'a str> {
    self.expect(StateWire::Varint)?;
    self.read_name_unchecked()
  }

  fn read_name_unchecked(&mut self) -> XrfResult<&'a str> {
    let index: u64 = self.read_raw_varint()?;

    self.find_name(index)
  }

  fn begin_frame(&mut self) -> XrfResult<()> {
    self.expect(StateWire::Delimited)?;

    let length: u64 = self.read_raw_varint()?;
    let length: usize = Self::bounded(length, self.get_end() - self.position, "bytes")?;

    self.ends.push(self.position + length);

    Ok(())
  }

  fn end_frame(&mut self, kind: &str) -> XrfResult<()> {
    let end: usize = self.get_end();

    if self.ends.pop().is_none() || self.position != end {
      return Err(XrfError::serialization(format!(
        "A save's {kind} holds {} bytes its reader did not read",
        end.saturating_sub(self.position)
      )));
    }

    Ok(())
  }
}
