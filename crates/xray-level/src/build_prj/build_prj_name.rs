use std::io::Write;

use serde::{Deserialize, Serialize};
use xray_chunk::{ChunkDataSource, ChunkReader, ChunkWriter};
use xrf_error::{XrfError, XrfResult};
use xrf_text::XrayEncoding;

/// Name in one of the editor's fixed buffers, `string128` or `string64`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BuildPrjName {
  pub value: String,
  /// Bytes from the terminator, included, to the end of the buffer. The editor writes the whole buffer, stale bytes
  /// too, and they are kept for a byte-for-byte rewrite.
  pub trailing: Vec<u8>,
}

impl BuildPrjName {
  /// Bytes a `string128` field occupies, for shader and texture names.
  pub const LONG_SIZE: usize = 128;

  /// Bytes a `string64` field occupies, for light control names.
  pub const SHORT_SIZE: usize = 64;

  /// Creates a name padded with zeros to `size` bytes.
  ///
  /// # Errors
  ///
  /// Returns an error when the name is not Windows-1251, or leaves no room for its terminator.
  pub fn new(value: &str, size: usize) -> XrfResult<Self> {
    let length: usize = XrayEncoding::WINDOWS_1251.encode(value)?.len();

    if length >= size {
      return Err(XrfError::invalid(format!(
        "Name '{value}' leaves no room for its terminator in {size} bytes"
      )));
    }

    Ok(Self {
      value: String::from(value),
      trailing: vec![0; size - length],
    })
  }

  /// Reads a field `size` bytes wide.
  ///
  /// # Errors
  ///
  /// Returns an error when fewer than `size` bytes remain, the field holds no terminator, or the name is not
  /// Windows-1251.
  pub fn read<D: ChunkDataSource>(reader: &mut ChunkReader<D>, size: usize) -> XrfResult<Self> {
    let bytes: Vec<u8> = reader.read_bytes(size)?;
    let Some(end) = bytes.iter().position(|byte| *byte == 0) else {
      return Err(XrfError::invalid(format!(
        "A {size}-byte build project name is not null terminated"
      )));
    };

    Ok(Self {
      value: XrayEncoding::WINDOWS_1251.decode_field(&bytes[..end])?,
      trailing: bytes[end..].to_vec(),
    })
  }

  /// Writes the field, `size` bytes wide.
  ///
  /// # Errors
  ///
  /// Returns an error when the name and its trailing bytes do not fill the field exactly, or the writer fails.
  pub fn write(&self, writer: &mut ChunkWriter, size: usize) -> XrfResult {
    let mut bytes: Vec<u8> = XrayEncoding::WINDOWS_1251.encode(&self.value)?;

    bytes.extend_from_slice(&self.trailing);

    if bytes.len() != size || self.trailing.first() != Some(&0) {
      return Err(XrfError::invalid(format!(
        "Name '{}' and its {} trailing bytes do not fill the {size}-byte field holding it",
        self.value,
        self.trailing.len()
      )));
    }

    writer.write_all(&bytes)?;

    Ok(())
  }
}
