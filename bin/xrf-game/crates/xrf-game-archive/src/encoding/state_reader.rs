use std::any::Any;
use std::sync::Arc;

use xrf_error::{XrfError, XrfResult};

use crate::archived::archived::Archived;
use crate::encoding::state_read_mode::StateReadMode;
use crate::encoding::state_read_note::StateReadNote;
use crate::encoding::state_varint::StateVarint;
use crate::encoding::state_wire::StateWire;
use crate::reference::state_key::StateKey;
use crate::reference::state_keys::StateKeys;
use crate::reference::state_resources::StateResources;

/// Reads a save [`crate::StateEncoder`] wrote back into values, by field name: an [`Archived`] type asks for its fields
/// and this answers what the save holds. Every length and count is checked against the bytes left before it is used,
/// so a damaged save is refused, never trusted.
pub struct StateReader<'a> {
  bytes: &'a [u8],
  position: usize,
  names: Vec<&'a str>,
  /// Where each struct, sequence or variant being read ends.
  ends: Vec<usize>,
  /// How the value of the field just named is framed, checked against how it is read.
  wire: Option<StateWire>,
  mode: StateReadMode,
  keys: &'a StateKeys<'a>,
  resources: Option<&'a mut dyn StateResources>,
  notes: Vec<StateReadNote>,
  /// The key a tolerant read just failed to find, and its table, which the item holding it is dropped for.
  missing_key: Option<(String, String)>,
}

impl<'a> StateReader<'a> {
  /// A reader of the save `bytes`, its references to game data found again through `keys`.
  ///
  /// # Errors
  ///
  /// When the name table does not read.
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

  /// Gives the resources a load finds again by key, as body models by visual.
  pub fn with_resources(mut self, resources: &'a mut dyn StateResources) -> Self {
    self.resources = Some(resources);
    self
  }

  /// Reads the save's value, which must take every byte left.
  ///
  /// # Errors
  ///
  /// When it does not read as a `T` or bytes are left after it.
  pub fn read_whole<T: Archived>(&mut self) -> XrfResult<T> {
    let value: T = T::read(self)?;

    if self.position != self.bytes.len() {
      return Err(XrfError::serialization(format!(
        "A save holds {} bytes after its value",
        self.bytes.len() - self.position
      )));
    }

    Ok(value)
  }

  /// Returns the differences a tolerant reading passed over.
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

  /// Reads a reference into the game data's table `space`, written by key, as the key of this game's table.
  ///
  /// # Errors
  ///
  /// When this game's table has no entry by the saved key.
  pub fn read_key(&mut self, space: &str) -> XrfResult<StateKey> {
    let key: &'a str = self.read_name()?;

    let index: u32 = self.keys.find_index(space, key).inspect_err(|_| {
      if self.mode == StateReadMode::Tolerant {
        self.missing_key = Some((space.to_owned(), key.to_owned()));
      }
    })?;

    Ok(StateKey::named(index, key))
  }

  /// Reads one item of a list, set or map with `read`. A tolerant reader drops an item naming a key the game no longer
  /// has, noted, passing to the end of what it framed, and answers `None`; any other error stands.
  ///
  /// # Errors
  ///
  /// As `read`, but for a missing key under a tolerant reader.
  pub fn read_item<T>(&mut self, read: impl FnOnce(&mut Self) -> XrfResult<T>) -> XrfResult<Option<T>> {
    let depth: usize = self.ends.len();
    let error: XrfError = match read(self) {
      Ok(item) => return Ok(Some(item)),
      Err(error) => error,
    };
    let Some((space, key)) = self.missing_key.take() else {
      return Err(error);
    };

    // The item's outermost frame still open ends it; an item that framed nothing ended with its key.
    if let Some(end) = self.ends.get(depth).copied() {
      self.position = end;
      self.ends.truncate(depth);
    }

    self.wire = None;
    self.notes.push(StateReadNote::Dropped { space, key });

    Ok(None)
  }

  /// Returns the resource of `kind` named `key`, as a body model by its visual.
  ///
  /// # Errors
  ///
  /// When no resources were given, none of `kind` has that key, or it is not a `T`.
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

  /// Starts reading a struct, whose fields follow until [`StateReader::read_field`] answers none.
  ///
  /// # Errors
  ///
  /// When the save holds no struct here.
  pub fn begin_struct(&mut self) -> XrfResult<()> {
    self.begin_frame()
  }

  /// Returns the name of the struct's next field, whose value is read next; `None` past its last.
  ///
  /// # Errors
  ///
  /// When the field's header does not read.
  pub fn read_field(&mut self) -> XrfResult<Option<&'a str>> {
    if self.position == self.get_end() {
      return Ok(None);
    }

    let header: u64 = self.read_raw_varint()?;
    let name: &'a str = self.find_name(header >> StateWire::BITS)?;

    self.wire = Some(StateWire::from_number(header & ((1 << StateWire::BITS) - 1))?);

    Ok(Some(name))
  }

  /// Passes over the value of `owner`'s field `field`, which nothing reads: an error to a strict reader, a note to a
  /// tolerant one.
  ///
  /// # Errors
  ///
  /// When the reader is strict or the value does not frame.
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

  /// Returns `owner`'s field `field` as read, or, missing from the save, an error to a strict reader and its default to
  /// a tolerant one, noted.
  ///
  /// # Errors
  ///
  /// When the field is missing and the reader is strict.
  pub fn take_field<T: Default>(&mut self, owner: &'static str, field: &str, value: Option<T>) -> XrfResult<T> {
    match value {
      Some(value) => Ok(value),
      None => self.default_field(owner, field, T::default),
    }
  }

  /// As [`StateReader::take_field`], with `default` making the value a missing field takes.
  ///
  /// # Errors
  ///
  /// When the field is missing and the reader is strict.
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

  /// The error of a struct missing field `field`, which no default stands for.
  pub fn refuse_missing(&self, owner: &'static str, field: &str) -> XrfError {
    XrfError::serialization(format!(
      "{owner}'s field '{field}' is missing from the save and has no default"
    ))
  }

  /// The error of a struct whose field `field` the save holds twice.
  pub fn refuse_repeated(&self, owner: &'static str, field: &str) -> XrfError {
    XrfError::serialization(format!("{owner}'s field '{field}' is in the save twice"))
  }

  /// Starts reading a list, set or map, returning its item count, each item read in order.
  ///
  /// # Errors
  ///
  /// When the save holds none here or its count passes the bytes it takes.
  pub fn begin_sequence(&mut self) -> XrfResult<usize> {
    self.begin_frame()?;

    let count: u64 = self.read_raw_varint()?;

    // Every value takes at least one byte, so a count past the bytes left is damage.
    Self::bounded(count, self.get_end() - self.position, "items")
  }

  pub fn end_sequence(&mut self) -> XrfResult<()> {
    self.end_frame("sequence")
  }

  /// Starts reading a fixed array of `length` items.
  ///
  /// # Errors
  ///
  /// When the save holds none here or one of another length.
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

  /// Starts reading an enum, returning its variant's name, its payload, if any, read next.
  ///
  /// # Errors
  ///
  /// When the save holds no variant here.
  pub fn begin_variant(&mut self) -> XrfResult<&'a str> {
    self.begin_frame()?;
    self.read_name_unchecked()
  }

  pub fn end_variant(&mut self) -> XrfResult<()> {
    self.end_frame("variant")
  }

  /// The error of an enum `owner` with no variant named `name`.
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

  /// Checks how the field just named is framed against `wire`, how it is read; a value inside another is unchecked.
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
