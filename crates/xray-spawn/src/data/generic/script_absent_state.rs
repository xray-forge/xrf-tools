use std::fmt::Debug;

use xray_chunk::ChunkFieldReader;
use xrf_error::{XrfError, XrfResult};

/// Reads script class fields that only a running simulation fills, such as a list's count or a `nil` time.
///
/// A spawn holds the empty value, which is checked and not kept. Any other value is refused, because the records after
/// it are not supported and a rewrite would drop them.
pub(crate) struct ScriptAbsentState;

impl ScriptAbsentState {
  /// Reads a byte `field` of `owner`, refusing any value but `absent`.
  ///
  /// # Errors
  ///
  /// Returns an error when the reader fails or the byte is not `absent`.
  pub(crate) fn read_u8<R: ChunkFieldReader>(reader: &mut R, owner: &str, field: &str, absent: u8) -> XrfResult {
    Self::ensure_absent(owner, field, &reader.read_u8()?, &absent)
  }

  /// Reads a `u16` `field` of `owner`, refusing any value but `absent`.
  ///
  /// # Errors
  ///
  /// Returns an error when the reader fails or the value is not `absent`.
  pub(crate) fn read_u16<R: ChunkFieldReader>(reader: &mut R, owner: &str, field: &str, absent: u16) -> XrfResult {
    Self::ensure_absent(owner, field, &reader.read_u16()?, &absent)
  }

  /// Reads a string `field` of `owner`, refusing any text but `absent`.
  ///
  /// # Errors
  ///
  /// Returns an error when the reader fails or the text is not `absent`.
  pub(crate) fn read_string<R: ChunkFieldReader>(reader: &mut R, owner: &str, field: &str, absent: &str) -> XrfResult {
    Self::ensure_absent(owner, field, &reader.read_w1251_string()?.as_str(), &absent)
  }

  fn ensure_absent<V: Debug + PartialEq>(owner: &str, field: &str, value: &V, absent: &V) -> XrfResult {
    if value == absent {
      return Ok(());
    }

    Err(XrfError::invalid(format!(
      "{owner} holds {field} {value:?} where a spawn holds {absent:?}: simulation state that is not read"
    )))
  }
}

#[cfg(test)]
mod tests {
  use xray_chunk::{ChunkReader, InMemoryChunkDataSource};
  use xrf_error::XrfResult;

  use crate::data::generic::script_absent_state::ScriptAbsentState;

  #[test]
  fn reads_the_empty_form_and_refuses_another() -> XrfResult {
    let mut reader: ChunkReader<InMemoryChunkDataSource> = ChunkReader::from_bytes(b"\x00\xff\xff\x00nil\0")?;

    ScriptAbsentState::read_u8(&mut reader, "test", "count", 0)?;
    ScriptAbsentState::read_u16(&mut reader, "test", "id", u16::MAX)?;

    let error: String = ScriptAbsentState::read_u8(&mut reader, "se_test", "squads count", 3)
      .expect_err("a count the spawn does not hold")
      .to_string();

    assert_eq!(
      error,
      "Invalid error: se_test holds squads count 0 where a spawn holds 3: simulation state that is not read"
    );

    ScriptAbsentState::read_string(&mut reader, "test", "game", "nil")?;
    assert!(reader.is_ended());

    Ok(())
  }
}
