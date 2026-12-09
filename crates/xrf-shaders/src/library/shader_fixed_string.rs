use std::io::Write;

use xrf_chunk::{ChunkDataSource, ChunkReader, ChunkWriter};
use xrf_error::{XrfError, XrfResult};
use xrf_text::XrayEncoding;

/// A fixed width, null terminated windows-1251 field, as the library stores a blender's names and its text properties.
pub(crate) struct ShaderFixedString;

impl ShaderFixedString {
  /// Reads a field of `size` bytes, `what` naming it in errors.
  ///
  /// # Errors
  ///
  /// When the chunk holds fewer than `size` bytes, when no terminator is inside the field, or when the bytes are not
  /// decodable.
  pub(crate) fn read<D: ChunkDataSource>(reader: &mut ChunkReader<D>, size: usize, what: &str) -> XrfResult<String> {
    let bytes: Vec<u8> = reader.read_bytes(size)?;
    let Some(end) = bytes.iter().position(|byte| *byte == 0) else {
      return Err(XrfError::invalid(format!("Shader {what} is not null terminated")));
    };

    Ok(XrayEncoding::WINDOWS_1251.decode_field(&bytes[..end])?)
  }

  /// Writes `value` as a field of `size` bytes, null padded the way the engine's own buffers are.
  ///
  /// # Errors
  ///
  /// When the value leaves no room for its terminator, which is the length the engine's own buffer would truncate at.
  pub(crate) fn write(writer: &mut ChunkWriter, value: &str, size: usize, what: &str) -> XrfResult {
    let bytes: Vec<u8> = XrayEncoding::WINDOWS_1251.encode(value)?;

    if bytes.len() >= size {
      return Err(XrfError::invalid(format!(
        "Shader {what} '{value}' does not fit in {size} bytes"
      )));
    }

    let mut buffer: Vec<u8> = vec![0; size];

    buffer[..bytes.len()].copy_from_slice(&bytes);

    writer.write_all(&buffer)?;

    Ok(())
  }
}
