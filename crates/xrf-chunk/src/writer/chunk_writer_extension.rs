use std::borrow::Cow;
use std::io::Write;

use xrf_error::{XrfError, XrfResult};
use xrf_text::XrayEncoding;

use crate::bounds::format_width::FormatWidth;
use crate::bytes::xray_write::XrayWrite;
use crate::read_write::chunk_read_write::ChunkReadWrite;
use crate::read_write::chunk_read_write_list::ChunkReadWriteList;
use crate::read_write::chunk_read_write_optional::ChunkReadWriteOptional;
use crate::read_write::chunk_record::ChunkRecord;
use crate::reader::chunk_line::ChunkLine;
use crate::writer::chunk_writer::ChunkWriter;

impl ChunkWriter {
  #[inline]
  pub fn write_xr<W: ChunkReadWrite>(&mut self, writable: &W) -> XrfResult {
    writable.write(self)
  }

  #[inline]
  pub fn write_xr_optional<W: ChunkReadWriteOptional>(&mut self, writable: Option<&W>) -> XrfResult {
    W::write_optional(self, writable)
  }

  #[inline]
  pub fn write_xr_list<W: ChunkReadWriteList>(&mut self, list: &[W]) -> XrfResult {
    W::write_list(self, list)
  }

  /// Write a float as the `u16` a range quantises it to, `IWriter::w_float_q16`.
  ///
  /// The inverse of [`crate::ChunkReader::read_f32_q16`] and rounds the way the engine does, half away from zero, so
  /// a value read and written back lands on the step it came from. A value outside the range is clamped rather than
  /// wrapped: the engine asserts on one, and silently writing a value that reads back as its opposite end is the
  /// worse failure for a writer whose output is meant to be byte identical.
  pub fn write_f32_q16(&mut self, value: f32, minimum: f32, maximum: f32) -> XrfResult<usize> {
    let span: f32 = maximum - minimum;
    let quantised: f32 = if span == 0.0 {
      0.0
    } else {
      ((value - minimum) / span * f32::from(u16::MAX)).round()
    };

    self.write_u16(quantised.clamp(0.0, f32::from(u16::MAX)) as u16)?;

    Ok(size_of::<u16>())
  }

  /// Write a null-terminated Windows-1251 string, returning the bytes written.
  pub fn write_w1251_string(&mut self, data: &str) -> XrfResult<usize> {
    let bytes: Cow<'_, [u8]> = XrayEncoding::WINDOWS_1251.encode_borrowed(data)?;

    self.write_all(&bytes)?;
    self.write_u8(0)?;

    Ok(bytes.len() + 1)
  }

  /// Write a windows1251 encoded string closed by the line terminator it was read with.
  ///
  /// The terminator is supplied rather than fixed because the engine accepts any run of `\r` and `\n`, and banks
  /// differ; see [`crate::ChunkReader::read_w1251_line`].
  ///
  /// # Errors
  ///
  /// Returns an error when the terminator is not a non-empty run of `\r` and `\n`, which would write a field no
  /// reader can find the end of.
  pub fn write_w1251_line(&mut self, data: &str, terminator: &str) -> XrfResult<usize> {
    if terminator.is_empty() || !terminator.bytes().all(ChunkLine::is_terminator) {
      return Err(XrfError::new_invalid_error(format!(
        "Cannot write line '{data}' terminated by '{}', expected a run of CR and LF",
        terminator.escape_debug()
      )));
    }

    let bytes: Cow<'_, [u8]> = XrayEncoding::WINDOWS_1251.encode_borrowed(data)?;

    self.write_all(&bytes)?;
    self.write_all(terminator.as_bytes())?;

    Ok(bytes.len() + terminator.len())
  }

  /// Write serialized vector into vector, where u32 count N is followed by N u16 entries.
  pub fn write_u16_vector(&mut self, data: &[u16]) -> XrfResult<usize> {
    let count: u32 = u32::narrow(data.len(), "u16 vector length")?;

    self.write_u32(count)?;
    self.write_records(data)?;

    Ok(size_of::<u32>() + size_of_val(data))
  }

  /// Write records back to back in one pass, as [`crate::ChunkReader::read_records`] reads them.
  ///
  /// # Errors
  ///
  /// Returns an error when the records' bytes are over the platform limit.
  pub fn write_records<R: ChunkRecord<SIZE>, const SIZE: usize>(&mut self, records: &[R]) -> XrfResult {
    let size: usize = records
      .len()
      .checked_mul(SIZE)
      .ok_or_else(|| XrfError::new_invalid_error("Records' bytes are over the platform limit"))?;

    // Room made once and filled in place: appending each record's bytes checks capacity per record and keeps small
    // records from vectorising, ten times slower for `u16`s.
    let start: usize = self.buffer.len();

    self.buffer.resize(start + size, 0);

    for (slot, record) in self.buffer[start..].as_chunks_mut::<SIZE>().0.iter_mut().zip(records) {
      *slot = record.encode();
    }

    Ok(())
  }
}

#[cfg(test)]
mod tests {
  use xrf_error::XrfResult;

  use crate::writer::chunk_writer::ChunkWriter;

  #[test]
  fn test_write_w1251_string_empty() -> XrfResult {
    let mut writer: ChunkWriter = ChunkWriter::new();

    assert_eq!(writer.write_w1251_string("")?, 1, "Expect 1 byte written");
    assert_eq!(writer.buffer, [0], "Expect null terminated empty written");
    assert_eq!(writer.bytes_written(), 1, "Expect 1 byte written");

    Ok(())
  }

  #[test]
  fn test_write_w1251_string_sample() -> XrfResult {
    let mut writer: ChunkWriter = ChunkWriter::new();

    assert_eq!(writer.write_w1251_string("abc")?, 4, "Expect 4 bytes written");
    assert_eq!(
      writer.buffer,
      [b'a', b'b', b'c', 0],
      "Expect null terminated string written"
    );
    assert_eq!(writer.bytes_written(), 4, "Expect 4 bytes written");

    Ok(())
  }

  #[test]
  fn test_write_w1251_line_sample() -> XrfResult {
    let mut writer: ChunkWriter = ChunkWriter::new();

    assert_eq!(writer.write_w1251_line("abc", "\r\n")?, 5, "Expect 5 bytes written");
    assert_eq!(
      writer.buffer,
      [b'a', b'b', b'c', b'\r', b'\n'],
      "Expect rn terminated string written"
    );

    Ok(())
  }

  #[test]
  fn writes_the_line_terminator_it_was_given() -> XrfResult {
    let mut writer: ChunkWriter = ChunkWriter::new();

    assert_eq!(writer.write_w1251_line("abc", "\n")?, 4, "Expect 4 bytes written");
    assert_eq!(writer.buffer, [b'a', b'b', b'c', b'\n'], "Expect n terminated string");

    Ok(())
  }

  #[test]
  fn refuses_to_write_a_line_no_reader_could_find_the_end_of() {
    let mut writer: ChunkWriter = ChunkWriter::new();

    for terminator in ["", " ", "\r\n\0"] {
      let error: String = writer
        .write_w1251_line("abc", terminator)
        .expect_err("expect a terminator that is not CR or LF to be refused")
        .to_string();

      assert!(
        error.contains("expected a run of CR and LF"),
        "Unexpected error: {error}"
      );
    }
  }

  #[test]
  fn test_write_u16_vector_empty() -> XrfResult {
    let mut writer: ChunkWriter = ChunkWriter::new();

    assert_eq!(writer.write_u16_vector(&[])?, 4, "Expect 4 bytes written");
    assert_eq!(writer.buffer, [0, 0, 0, 0], "Expect correct written data");
    assert_eq!(writer.bytes_written(), 4, "Expect 4 bytes written with empty vector");

    Ok(())
  }

  #[test]
  fn test_write_u16_vector_samples() -> XrfResult {
    let mut writer: ChunkWriter = ChunkWriter::new();

    assert_eq!(writer.write_u16_vector(&[1, 2, 3, 4])?, 12, "Expect 12 bytes written");
    assert_eq!(
      writer.buffer,
      [4, 0, 0, 0, 1, 0, 2, 0, 3, 0, 4, 0],
      "Expect correct written data"
    );
    assert_eq!(writer.bytes_written(), 12, "Expect 12 bytes written with empty vector");

    Ok(())
  }
}
