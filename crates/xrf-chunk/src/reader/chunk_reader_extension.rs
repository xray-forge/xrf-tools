use std::io::{Read, SeekFrom};

use xrf_error::{XrfError, XrfResult};

use crate::bounds::declared_count::DeclaredCount;
use crate::bytes::xray_read::XrayRead;
use crate::read_write::chunk_read_write::ChunkReadWrite;
use crate::read_write::chunk_read_write_list::ChunkReadWriteList;
use crate::read_write::chunk_read_write_optional::ChunkReadWriteOptional;
use crate::reader::chunk_reader::ChunkReader;
use crate::source::chunk_data_source::ChunkDataSource;

impl<D: ChunkDataSource> ChunkReader<D> {
  #[inline]
  pub fn read_xr<C: ChunkReadWrite>(&mut self) -> XrfResult<C> {
    C::read::<D>(self)
  }

  #[inline]
  pub fn read_xr_optional<C: ChunkReadWriteOptional>(&mut self) -> XrfResult<Option<C>> {
    C::read_optional::<D>(self)
  }

  #[inline]
  pub fn read_xr_list<C: ChunkReadWriteList>(&mut self) -> XrfResult<Vec<C>> {
    C::read_list::<D>(self)
  }

  /// Reads a chunk whose whole payload is one `u8`.
  ///
  /// # Errors
  ///
  /// Returns an error when the payload is shorter or longer than the value.
  pub fn read_u8_payload(&mut self) -> XrfResult<u8> {
    self.read_whole_payload("All data should be read in u8 chunk", |reader| Ok(reader.read_u8()?))
  }

  /// Reads a chunk whose whole payload is one `u16`; see [`Self::read_u8_payload`] for the errors.
  pub fn read_u16_payload(&mut self) -> XrfResult<u16> {
    self.read_whole_payload("All data should be read in u16 chunk", |reader| Ok(reader.read_u16()?))
  }

  /// Reads a chunk whose whole payload is one `u32`; see [`Self::read_u8_payload`] for the errors.
  pub fn read_u32_payload(&mut self) -> XrfResult<u32> {
    self.read_whole_payload("All data should be read in u32 chunk", |reader| Ok(reader.read_u32()?))
  }

  /// Reads a chunk whose whole payload is one `f32`; see [`Self::read_u8_payload`] for the errors.
  pub fn read_f32_payload(&mut self) -> XrfResult<f32> {
    self.read_whole_payload("All data should be read in f32 chunk", |reader| Ok(reader.read_f32()?))
  }

  /// Reads a chunk whose whole payload is three `f32`s; see [`Self::read_u8_payload`] for the errors.
  pub fn read_f32_vector_payload(&mut self) -> XrfResult<(f32, f32, f32)> {
    self.read_whole_payload("All data should be read in f32 vector chunk", |reader| {
      Ok((reader.read_f32()?, reader.read_f32()?, reader.read_f32()?))
    })
  }

  /// Reads a chunk whose whole payload is one null-terminated string; see [`Self::read_u8_payload`] for the errors.
  pub fn read_w1251_string_payload(&mut self) -> XrfResult<String> {
    self.read_whole_payload("All data should be read in string chunk", Self::read_w1251_string)
  }

  /// Returns an empty vector with room for a declared record count, checked against the bytes remaining in the chunk.
  ///
  /// `min_record_size` counts only the bytes every record always takes; see [`DeclaredCount`].
  pub fn reserve_declared<C>(&self, count: u64, min_record_size: u64, what: &str) -> XrfResult<Vec<C>> {
    DeclaredCount::new(count, what).reserve(self.read_bytes_remain(), min_record_size)
  }

  /// Reads the rest of the chunk as fixed-size records with no stored count, as the engine does for a chunk it casts to
  /// an array.
  ///
  /// Each record reads itself field by field through [`ChunkReadWrite`]. A record whose every byte pattern is valid is
  /// a [`crate::ChunkRecord`] and reads faster with [`Self::read_remaining_records`]. `what` names the chunk in the
  /// errors.
  ///
  /// # Errors
  ///
  /// Returns an error when the payload does not divide into whole `record_size` byte records, a record cannot be read,
  /// or the records do not end exactly at the chunk end.
  pub fn read_xr_records<C: ChunkReadWrite>(&mut self, record_size: u64, what: &str) -> XrfResult<Vec<C>> {
    let size: u64 = self.read_bytes_remain();

    if !size.is_multiple_of(record_size) {
      return Err(XrfError::invalid(format!(
        "Unexpected {what} of {size} bytes, which does not divide into {record_size} byte records"
      )));
    }

    let count: u64 = size / record_size;
    let mut records: Vec<C> = self.reserve_declared(count, record_size, what)?;

    for _ in 0..count {
      records.push(C::read::<D>(self)?);
    }

    self.ensure_read(&format!("Expect all data to be read from {what}"))?;

    Ok(records)
  }

  /// Reads a `u32` count followed by that many `u16` values.
  pub fn read_u16_vector(&mut self) -> XrfResult<Vec<u16>> {
    let count: u32 = self.read_u32()?;

    self.read_records(count.into(), "u16 vector")
  }

  /// Reads a float stored as a `u16` spread across a range, `IReader::r_float_q16`.
  ///
  /// The format is lossy; the value returned is the one the engine reads, without further rounding.
  pub fn read_f32_q16(&mut self, minimum: f32, maximum: f32) -> XrfResult<f32> {
    let value: u16 = self.read_u16()?;

    Ok(f32::from(value) * (maximum - minimum) / f32::from(u16::MAX) + minimum)
  }

  /// Reads `count` raw bytes.
  ///
  /// # Errors
  ///
  /// Returns an error, before reading anything, when fewer than `count` bytes remain in the chunk.
  pub fn read_bytes(&mut self, count: usize) -> XrfResult<Vec<u8>> {
    self.ensure_bytes_remain(count)?;

    Ok(self.data.read_bytes(count)?)
  }

  /// Passes the next `count` bytes to `visit` and moves past them, without a copy where the source allows
  /// ([`ChunkDataSource::read_with`]).
  ///
  /// # Errors
  ///
  /// Returns an error, before reading anything, when fewer than `count` bytes remain in the chunk.
  pub fn read_with<R>(&mut self, count: usize, visit: impl FnOnce(&[u8]) -> R) -> XrfResult<R> {
    self.ensure_bytes_remain(count)?;

    Ok(self.data.read_with(count, visit)?)
  }

  /// Moves past the next `count` bytes without reading them.
  ///
  /// # Errors
  ///
  /// Returns an error, before moving, when fewer than `count` bytes remain in the chunk.
  pub fn skip_bytes(&mut self, count: usize) -> XrfResult {
    self.ensure_bytes_remain(count)?;
    let offset: i64 = i64::try_from(count).expect("bytes left in a chunk fit a seek offset");

    self.data.set_seek(SeekFrom::Current(offset))?;

    Ok(())
  }

  /// Refuses a read of more bytes than the chunk has left.
  fn ensure_bytes_remain(&self, count: usize) -> XrfResult {
    if count as u64 > self.read_bytes_remain() {
      return Err(XrfError::invalid(format!(
        "Requested {count} bytes, but only {} remain in the chunk",
        self.read_bytes_remain()
      )));
    }

    Ok(())
  }

  /// Passes the rest of the chunk to `visit` and moves past it, as [`Self::read_with`] does.
  pub fn read_remaining_with<R>(&mut self, visit: impl FnOnce(&[u8]) -> R) -> XrfResult<R> {
    let count: usize = usize::try_from(self.read_bytes_remain())
      .map_err(|_| XrfError::invalid("Chunk remainder is over the platform limit"))?;

    Ok(self.data.read_with(count, visit)?)
  }

  /// Reads all remaining bytes.
  pub fn read_remaining(&mut self) -> XrfResult<Vec<u8>> {
    let mut buf: Vec<u8> = Vec::new();

    self.read_to_end(&mut buf)?;

    Ok(buf)
  }

  /// Reads one value and checks that it was the whole payload.
  ///
  /// # Errors
  ///
  /// Returns `read`'s error, or `message` when bytes are left after it.
  pub fn read_whole_payload<V>(&mut self, message: &str, read: impl FnOnce(&mut Self) -> XrfResult<V>) -> XrfResult<V> {
    let value: V = read(self)?;

    self.ensure_read(message)?;

    Ok(value)
  }

  /// Reads children numbered 0, 1, 2 in order, refusing any other numbering. The SDK stops at the first missing number,
  /// so the editor would not see children past a gap.
  ///
  /// # Errors
  ///
  /// Returns an error when a child is malformed or out of place, or when `read` fails; `what` names the children.
  pub fn read_numbered_children<I>(
    &mut self,
    what: &str,
    mut read: impl FnMut(&mut Self) -> XrfResult<I>,
  ) -> XrfResult<Vec<I>> {
    let children: Vec<Self> = self.read_children()?;
    let mut items: Vec<I> = Vec::with_capacity(children.len());

    for (index, mut child) in children.into_iter().enumerate() {
      if u64::from(child.id) != index as u64 {
        return Err(XrfError::invalid(format!(
          "Unexpected {what} chunk {} at position {index}, the editor numbers them from 0 without gaps",
          child.id
        )));
      }

      items.push(read(&mut child)?);
    }

    Ok(items)
  }
}

#[cfg(test)]
mod tests {
  use xrf_error::XrfResult;

  use crate::bytes::xray_read::XrayRead;
  use crate::bytes::xray_write::XrayWrite;
  use crate::read_write::chunk_read_write::ChunkReadWrite;
  use crate::reader::chunk_reader::ChunkReader;
  use crate::source::chunk_data_source::ChunkDataSource;
  use crate::source::chunk_memory_source::InMemoryChunkDataSource;
  use crate::writer::chunk_writer::ChunkWriter;

  #[test]
  fn test_read_u16_vector() -> XrfResult {
    let mut chunk: ChunkReader<InMemoryChunkDataSource> =
      ChunkReader::from_bytes(&[4, 0, 0, 0, 0, 0, 1, 0, 2, 0, 3, 0])?;

    assert_eq!(chunk.read_bytes_remain(), 12, "Expect 12 bytes remaining");
    assert_eq!(chunk.cursor_pos(), 0, "Expect 0 bytes read");

    assert_eq!(
      chunk.read_u16_vector()?,
      vec!(0u16, 1u16, 2u16, 3u16),
      "Expect correctly read vector"
    );
    assert_eq!(chunk.cursor_pos(), 12, "Expect 12 bytes read");

    Ok(())
  }

  #[test]
  fn test_read_bytes() -> XrfResult {
    let mut chunk: ChunkReader<InMemoryChunkDataSource> = ChunkReader::from_bytes(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9])?;

    assert_eq!(chunk.read_bytes_remain(), 10, "Expect 10 bytes remaining");
    assert_eq!(chunk.cursor_pos(), 0, "Expect 0 bytes read");

    assert_eq!(
      chunk.read_bytes(10)?,
      vec!(0, 1, 2, 3, 4, 5, 6, 7, 8, 9),
      "Expect correctly read raw bytes"
    );
    assert_eq!(chunk.cursor_pos(), 10, "Expect 10 bytes read");

    Ok(())
  }

  #[test]
  fn rejects_byte_count_larger_than_remaining_payload_before_reading() -> XrfResult {
    let mut chunk: ChunkReader<InMemoryChunkDataSource> = ChunkReader::from_bytes(&[1, 2])?;
    let error: String = chunk
      .read_bytes(1_000)
      .expect_err("expect the requested byte count to exceed the payload")
      .to_string();

    assert!(error.contains("Requested 1000 bytes"), "Unexpected error: {error}");
    assert_eq!(chunk.cursor_pos(), 0);

    Ok(())
  }

  #[test]
  fn skips_and_lends_bytes_within_the_payload_only() -> XrfResult {
    let mut chunk: ChunkReader<InMemoryChunkDataSource> = ChunkReader::from_bytes(&[0, 1, 2, 3, 4, 5, 6, 7])?;

    chunk.skip_bytes(3)?;

    assert_eq!(chunk.read_with(4, <[u8]>::to_vec)?, vec![3, 4, 5, 6]);
    assert_eq!(chunk.cursor_pos(), 7);

    for error in [
      chunk.skip_bytes(2).expect_err("expect the skip to exceed the payload"),
      chunk
        .read_with(2, |_| ())
        .expect_err("expect the read to exceed the payload"),
    ] {
      assert!(
        error.to_string().contains("Requested 2 bytes, but only 1 remain"),
        "Unexpected error: {error}"
      );
    }

    assert_eq!(
      chunk.cursor_pos(),
      7,
      "a refused count to leave the cursor where it was"
    );

    Ok(())
  }

  #[test]
  fn test_read_remaining() -> XrfResult {
    assert_eq!(ChunkReader::from_bytes(&[0, 1, 2])?.read_remaining()?, vec![0, 1, 2]);
    assert_eq!(ChunkReader::from_bytes(&[0])?.read_remaining()?, vec![0]);
    // An empty chunk, since a reader cannot be opened over an empty source.
    let mut empty: ChunkReader<InMemoryChunkDataSource> = ChunkReader::from_bytes(&[0; 8])?.read_child_by_index(0)?;

    assert_eq!(empty.read_remaining()?, Vec::<u8>::new());

    Ok(())
  }

  #[test]
  fn reads_a_payload_holding_exactly_one_value() -> XrfResult {
    assert_eq!(ChunkReader::from_bytes(&[7])?.read_u8_payload()?, 7);
    assert_eq!(ChunkReader::from_bytes(&[1, 0, 0, 0])?.read_u32_payload()?, 1);
    assert_eq!(ChunkReader::from_bytes(b"abc\0")?.read_w1251_string_payload()?, "abc");

    Ok(())
  }

  #[test]
  fn refuses_a_payload_with_bytes_left_after_its_value() -> XrfResult {
    let error: String = ChunkReader::from_bytes(&[1, 0, 0, 0, 9])?
      .read_u32_payload()
      .expect_err("expect the trailing byte to be refused")
      .to_string();

    assert_eq!(
      error,
      "Invalid error: Chunk is not ended, 1 bytes remain: All data should be read in u32 chunk"
    );

    Ok(())
  }

  #[test]
  fn bounds_a_declared_count_by_the_bytes_remaining_in_the_chunk() -> XrfResult {
    let chunk: ChunkReader<InMemoryChunkDataSource> = ChunkReader::from_bytes(&[0, 1, 2, 3, 4, 5, 6, 7])?;

    assert_eq!(chunk.reserve_declared::<u64>(1, 8, "test records")?.capacity(), 1);

    let error: String = chunk
      .reserve_declared::<u64>(2, 8, "test records")
      .expect_err("expect the declared count to exceed the remaining bytes")
      .to_string();

    assert!(
      error.contains("test records declares 2 entries"),
      "Unexpected error: {error}"
    );
    assert!(error.contains("only 8 remain"), "Unexpected error: {error}");

    Ok(())
  }

  #[derive(Debug, PartialEq)]
  struct Record(u32);

  impl ChunkReadWrite for Record {
    fn read<D: ChunkDataSource>(reader: &mut ChunkReader<D>) -> XrfResult<Self> {
      Ok(Self(reader.read_u32()?))
    }

    fn write(&self, writer: &mut ChunkWriter) -> XrfResult {
      Ok(writer.write_u32(self.0)?)
    }
  }

  #[test]
  fn reads_a_packed_run_of_records_counted_by_its_size() -> XrfResult {
    let mut chunk: ChunkReader<InMemoryChunkDataSource> = ChunkReader::from_bytes(&[1, 0, 0, 0, 2, 0, 0, 0])?;

    assert_eq!(
      chunk.read_xr_records::<Record>(4, "test records")?,
      vec![Record(1), Record(2)]
    );
    assert!(chunk.is_ended());

    Ok(())
  }

  #[test]
  fn refuses_a_record_run_that_does_not_divide_into_whole_records() -> XrfResult {
    let error: String = ChunkReader::from_bytes(&[1, 0, 0, 0, 2])?
      .read_xr_records::<Record>(4, "test records")
      .expect_err("expect the trailing byte to be refused")
      .to_string();

    assert_eq!(
      error,
      "Invalid error: Unexpected test records of 5 bytes, which does not divide into 4 byte records"
    );

    Ok(())
  }

  fn children_of(ids: &[u32]) -> XrfResult<Vec<u8>> {
    let mut parent: ChunkWriter = ChunkWriter::new();

    for id in ids {
      let mut child: ChunkWriter = ChunkWriter::new();

      child.write_u32(*id)?;
      child.flush_chunk_into(&mut parent.buffer, *id)?;
    }

    Ok(parent.buffer)
  }

  fn read_numbered(ids: &[u32]) -> XrfResult<Vec<u32>> {
    ChunkReader::from_bytes(&children_of(ids)?)?.read_numbered_children("test child", |child| Ok(child.read_u32()?))
  }

  #[test]
  fn reads_children_numbered_from_zero_and_refuses_a_gap_or_another_order() -> XrfResult {
    assert_eq!(read_numbered(&[0, 1, 2])?, vec![0, 1, 2]);

    for ids in [&[0, 2][..], &[1][..], &[1, 0][..]] {
      let error: String = read_numbered(ids)
        .expect_err("expect a numbering the editor does not open to be refused")
        .to_string();

      assert!(error.contains("test child chunk"), "{ids:?}: {error}");
    }

    Ok(())
  }

  #[test]
  fn rejects_u16_vector_count_larger_than_remaining_payload() -> XrfResult {
    let mut chunk: ChunkReader<InMemoryChunkDataSource> = ChunkReader::from_bytes(&[2, 0, 0, 0, 1, 0])?;
    let error: String = chunk
      .read_u16_vector()
      .expect_err("expect the declared count to exceed the payload")
      .to_string();

    assert!(
      error.contains("u16 vector declares 2 entries"),
      "Unexpected error: {error}"
    );
    assert!(error.contains("only 2 remain"), "Unexpected error: {error}");

    Ok(())
  }

  #[test]
  fn rejects_u16_vector_count_larger_than_remaining_payload_through_the_field_trait() -> XrfResult {
    let mut chunk: ChunkReader<InMemoryChunkDataSource> = ChunkReader::from_bytes(&[2, 0, 0, 0, 1, 0])?;
    let error: String = crate::field::chunk_field_reader::ChunkFieldReader::read_u16_vector(&mut chunk)
      .expect_err("expect the declared count to exceed the payload")
      .to_string();

    assert!(
      error.contains("u16 vector declares 2 entries"),
      "Unexpected error: {error}"
    );

    Ok(())
  }
}
