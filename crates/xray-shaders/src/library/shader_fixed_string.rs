use std::io::Write;

use xray_chunk::{ChunkDataSource, ChunkReader, ChunkWriter};
use xrf_error::{XrfError, XrfResult};
use xrf_text::XrayEncoding;

/// Fixed-size, null-terminated Windows-1251 field, used for a blender's names and text properties.
pub(crate) struct ShaderFixedString;

impl ShaderFixedString {
  /// Reads a field of `size` bytes; `what` names it in errors.
  ///
  /// # Errors
  ///
  /// Returns an error when the chunk has fewer than `size` bytes, the field has no terminator, or its bytes cannot be
  /// decoded.
  pub(crate) fn read<D: ChunkDataSource>(reader: &mut ChunkReader<D>, size: usize, what: &str) -> XrfResult<String> {
    let bytes: Vec<u8> = reader.read_bytes(size)?;
    let Some(end) = bytes.iter().position(|byte| *byte == 0) else {
      return Err(XrfError::invalid(format!("Shader {what} is not null terminated")));
    };

    Ok(XrayEncoding::WINDOWS_1251.decode_field(&bytes[..end])?)
  }

  /// Writes `value` as a field of `size` bytes, padded with nulls.
  ///
  /// # Errors
  ///
  /// Returns an error when the value leaves no room for its terminator.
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
