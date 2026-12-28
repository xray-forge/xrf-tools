use std::io::Write;

use xray_chunk::{ChunkDataSource, ChunkReader, ChunkWriter};
use xrf_error::XrfResult;

use crate::chunks::thm_extra_chunk::ThmExtraChunk;
use crate::chunks::thm_trailing_bytes::ThmTrailingBytes;

/// Chunk reading and writing shared by every thumbnail kind, which writes each file back as it was read.
///
/// A chunk read into a field keeps the bytes past its fields, and any other chunk is kept whole.
pub(crate) struct ThmChunks;

impl ThmChunks {
  /// Keeps what `chunk` holds past what its reader took: whole in `extra` when no field took it, or else as `trailing`
  /// bytes.
  ///
  /// The SDK's readers ignore such bytes, and some writers leave them: some texture packs have a type chunk a byte
  /// longer.
  pub(crate) fn keep_rest<D: ChunkDataSource>(
    chunk: &mut ChunkReader<D>,
    is_folded: bool,
    extra: &mut Vec<ThmExtraChunk>,
    trailing: &mut Vec<ThmTrailingBytes>,
  ) -> XrfResult {
    let rest: Vec<u8> = chunk.read_remaining()?;

    if !is_folded {
      extra.push(ThmExtraChunk {
        id: chunk.id,
        data: rest,
      });
    } else if !rest.is_empty() {
      trailing.push(ThmTrailingBytes {
        id: chunk.id,
        data: rest,
      });
    }

    Ok(())
  }

  /// Writes a chunk of `id` with its fields, then the bytes `trailing` kept past them.
  pub(crate) fn write(
    destination: &mut dyn Write,
    id: u32,
    trailing: &[ThmTrailingBytes],
    fill: impl FnOnce(&mut ChunkWriter) -> XrfResult,
  ) -> XrfResult {
    let mut writer: ChunkWriter = ChunkWriter::new();

    fill(&mut writer)?;

    for kept in trailing.iter().filter(|kept| kept.id == id) {
      writer.write_all(&kept.data)?;
    }

    writer.flush_chunk_into(destination, id)?;

    Ok(())
  }

  /// Writes every chunk no field holds, as it was read.
  pub(crate) fn write_extra(destination: &mut dyn Write, extra: &[ThmExtraChunk]) -> XrfResult {
    for chunk in extra {
      ChunkWriter::write_framed(destination, chunk.id, &chunk.data)?;
    }

    Ok(())
  }
}
