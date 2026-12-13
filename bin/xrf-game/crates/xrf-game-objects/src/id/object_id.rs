use std::cmp::Ordering;
use std::fmt::{self, Display, Formatter};

use xrf_error::{XrfError, XrfResult};

use crate::archive::archived::Archived;
use crate::archive::state_reader::StateReader;
use crate::archive::state_writer::StateWriter;
use crate::digest::state_digest::StateDigest;
use crate::digest::state_hasher::StateHasher;

/// Object id, the key of every table: a registry slot and its generation in 53 bits (index in the low 32, generation in
/// the next 21), so it fits a Lua double and JSON exactly. The generation lets freed slots be reused without stale ids
/// from hooks or saves naming the new object; exhausted slots are retired. Ids order by slot.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ObjectId(u64);

impl ObjectId {
  /// Bits of the slot index, the lowest.
  const INDEX_BITS: u32 = 32;

  /// Bits of the generation, above the index.
  const GENERATION_BITS: u32 = 21;

  /// Last generation of a slot; a slot freed at it is retired.
  pub const MAX_GENERATION: u32 = (1 << Self::GENERATION_BITS) - 1;

  /// Creates the id of slot `index` at `generation`; `None` past the last generation.
  pub fn new(index: u32, generation: u32) -> Option<Self> {
    if generation > Self::MAX_GENERATION {
      return None;
    }

    Some(Self((u64::from(generation) << Self::INDEX_BITS) | u64::from(index)))
  }

  /// Creates the generation-0 id of slot `index`, as new game objects use.
  pub fn of_index(index: u32) -> Self {
    Self(u64::from(index))
  }

  /// Parses a raw id from a script, save or JSON; `None` past 53 bits.
  pub const fn of_raw(raw: u64) -> Option<Self> {
    if raw >> (Self::INDEX_BITS + Self::GENERATION_BITS) != 0 {
      return None;
    }

    Some(Self(raw))
  }

  /// Returns the raw number used by scripts, saves and JSON.
  pub const fn get_raw(self) -> u64 {
    self.0
  }

  /// Returns the slot index.
  pub const fn get_index(self) -> u32 {
    self.0 as u32
  }

  /// Returns the generation, from 0.
  pub const fn get_generation(self) -> u32 {
    (self.0 >> Self::INDEX_BITS) as u32
  }

  /// Returns the slot's next-generation id; `None` once exhausted.
  pub(crate) fn get_next_generation(self) -> Option<Self> {
    Self::new(self.get_index(), self.get_generation() + 1)
  }

  /// Returns the slot as a table position.
  pub(crate) fn get_slot(self) -> usize {
    usize::try_from(self.get_index()).unwrap_or(usize::MAX)
  }
}

impl Ord for ObjectId {
  /// Orders by slot, then generation.
  fn cmp(&self, other: &Self) -> Ordering {
    self
      .get_index()
      .cmp(&other.get_index())
      .then_with(|| self.get_generation().cmp(&other.get_generation()))
  }
}

impl PartialOrd for ObjectId {
  fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
    Some(self.cmp(other))
  }
}

impl StateDigest for ObjectId {
  /// Writes the raw number.
  fn digest(&self, hasher: &mut StateHasher) {
    let Self(raw) = self;

    raw.digest(hasher);
  }
}

impl Archived for ObjectId {
  /// Writes the raw number.
  fn write<W: StateWriter>(&self, writer: &mut W) {
    let Self(raw) = self;

    writer.write_u64(*raw);
  }

  fn read(reader: &mut StateReader<'_>) -> XrfResult<Self> {
    let raw: u64 = reader.read_u64()?;

    Self::of_raw(raw).ok_or_else(|| XrfError::serialization(format!("A save holds object id {raw}, past 53 bits")))
  }
}

impl Display for ObjectId {
  /// Formats the raw number for scripts and logs.
  fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
    write!(formatter, "{}", self.0)
  }
}
