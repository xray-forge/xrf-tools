use xray_chunk::{ChunkDataSource, ChunkReadWrite, ChunkReader, ChunkWriter, XrayRead, XrayWrite};
use xrf_bytes::FormatWidth;
use xrf_error::{XrfError, XrfResult};

/// Chunk reading and writing shared by every container of an editable object.
pub(crate) struct EditableChunks;

impl EditableChunks {
  /// Writes one child chunk with the content `write` produces into `destination`.
  pub(crate) fn write(
    destination: &mut ChunkWriter,
    id: u32,
    write: impl FnOnce(&mut ChunkWriter) -> XrfResult,
  ) -> XrfResult {
    let mut writer: ChunkWriter = ChunkWriter::new();

    write(&mut writer)?;
    writer.flush_chunk_into(destination, id)?;

    Ok(())
  }

  /// Writes child chunks numbered from zero, as the SDK stores meshes and bones; it stops reading at the first missing
  /// number.
  pub(crate) fn write_numbered<I>(
    destination: &mut ChunkWriter,
    items: &[I],
    write: impl Fn(&I, &mut ChunkWriter) -> XrfResult,
  ) -> XrfResult {
    for (index, item) in items.iter().enumerate() {
      Self::write(destination, u32::narrow(index, "Numbered chunk")?, |writer| {
        write(item, writer)
      })?;
    }

    Ok(())
  }

  /// Reads a field from a chunk and fails when bytes remain after it.
  pub(crate) fn read_whole<D: ChunkDataSource, V>(
    chunk: &mut ChunkReader<D>,
    what: &str,
    read: impl FnOnce(&mut ChunkReader<D>) -> XrfResult<V>,
  ) -> XrfResult<V> {
    let value: V = read(chunk)?;

    chunk.ensure_read(&format!("Expect all data to be read from {what} chunk"))?;

    Ok(value)
  }

  /// Reads a `u32` count and that many records, checking the count against the bytes left before reserving.
  pub(crate) fn read_counted<D: ChunkDataSource, R>(
    chunk: &mut ChunkReader<D>,
    min_record_size: u64,
    what: &str,
    read: impl Fn(&mut ChunkReader<D>) -> XrfResult<R>,
  ) -> XrfResult<Vec<R>> {
    let count: u32 = chunk.read_u32()?;
    let mut records: Vec<R> = chunk.reserve_declared(count.into(), min_record_size, what)?;

    for _ in 0..count {
      records.push(read(chunk)?);
    }

    Ok(records)
  }

  /// Writes a `u32` count and the records.
  pub(crate) fn write_counted<R: ChunkReadWrite>(writer: &mut ChunkWriter, records: &[R], what: &str) -> XrfResult {
    writer.write_u32(u32::narrow(records.len(), what)?)?;

    for record in records {
      record.write(writer)?;
    }

    Ok(())
  }

  /// Fails when a chunk the SDK requires is missing.
  pub(crate) fn require<V>(value: Option<V>, what: &str) -> XrfResult<V> {
    value.ok_or_else(|| XrfError::invalid(format!("Editable object carries no {what} chunk")))
  }

  /// Fails on a version the SDK does not load.
  pub(crate) fn require_version(version: u16, expected: u16, what: &str) -> XrfResult {
    if version == expected {
      Ok(())
    } else {
      Err(XrfError::unsupported(format!(
        "Unexpected {what} version {version}, the SDK loads only version {expected}"
      )))
    }
  }
}
