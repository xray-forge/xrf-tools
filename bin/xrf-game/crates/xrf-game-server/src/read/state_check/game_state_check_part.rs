use std::time::{Duration, Instant};

use xrf_error::XrfResult;
use xrf_game_serialization::{
  StateEncoder, StateHasher, StateKeys, StateReadMode, StateReader, StateResources, StateSerialize,
};

/// Check of one part of the world, written as a save and read back strictly.
///
/// A save leaves out transient fields and engine handles, so equality is not checked. The part passes when it writes
/// the same bytes again and has the same digest. A part with engine handles has the same digest only once a load
/// rebuilds them.
#[derive(Clone, Debug)]
pub(crate) struct GameStateCheckPart {
  pub(crate) name: &'static str,
  pub(crate) bytes: usize,
  pub(crate) encode: Duration,
  pub(crate) decode: Duration,
  /// Whether the part read back writes the same bytes.
  pub(crate) is_save_kept: bool,
  /// Whether the part read back has the same digest.
  pub(crate) is_digest_kept: bool,
  /// Error of the write or the read, if either failed.
  pub(crate) error: Option<String>,
}

impl GameStateCheckPart {
  /// Writes `value` through `keys` and reads it back strictly, with its resources found in `resources`.
  pub(crate) fn check<T: StateSerialize>(
    name: &'static str,
    value: &T,
    keys: &StateKeys<'_>,
    resources: Option<&mut dyn StateResources>,
  ) -> Self {
    let started: Instant = Instant::now();
    let written: XrfResult<Vec<u8>> = Self::encode(value, keys);
    let encode: Duration = started.elapsed();
    let bytes: Vec<u8> = match written {
      Ok(bytes) => bytes,
      Err(error) => return Self::failed(name, encode, error.to_string()),
    };
    let started: Instant = Instant::now();
    let read: XrfResult<T> = StateReader::new(&bytes, StateReadMode::Strict, keys).and_then(|reader| {
      let mut reader: StateReader<'_> = match resources {
        Some(resources) => reader.with_resources(resources),
        None => reader,
      };

      reader.read_whole::<T>()
    });
    let decode: Duration = started.elapsed();

    match read {
      Ok(read) => Self {
        name,
        bytes: bytes.len(),
        encode,
        decode,
        is_save_kept: Self::encode(&read, keys).is_ok_and(|again| again == bytes),
        is_digest_kept: StateHasher::hash_of(&read) == StateHasher::hash_of(value),
        error: None,
      },
      Err(error) => Self {
        bytes: bytes.len(),
        decode,
        ..Self::failed(name, encode, error.to_string())
      },
    }
  }

  /// Returns whether the part failed: not written, not read back, or read back with other bytes or another digest.
  pub(crate) fn is_failed(&self) -> bool {
    self.error.is_some() || !self.is_save_kept || !self.is_digest_kept
  }

  fn encode<T: StateSerialize>(value: &T, keys: &StateKeys<'_>) -> XrfResult<Vec<u8>> {
    let mut encoder: StateEncoder<'_> = StateEncoder::new(keys);

    value.write(&mut encoder);
    encoder.finish()
  }

  fn failed(name: &'static str, encode: Duration, error: String) -> Self {
    Self {
      name,
      bytes: 0,
      encode,
      decode: Duration::ZERO,
      is_save_kept: false,
      is_digest_kept: false,
      error: Some(error),
    }
  }
}
