use std::path::Path;

use xray_chunk::{ChunkDataSource, ChunkReader, ChunkWriter};
use xrf_error::{XrfError, XrfResult};
use xrf_fs::format_path;

use crate::chunks::skeleton::ogf_kinematics_chunk::OgfKinematicsChunk;
use crate::residue::OgfNormalization;

/// Steps shared by both ogf patchers.
pub(crate) struct OgfRawPatch;

impl OgfRawPatch {
  /// Reads the whole source file.
  pub(crate) fn read_source(source: &Path) -> XrfResult<Vec<u8>> {
    xrf_fs::read(source).map_err(|error| {
      XrfError::io(
        format!("OGF file was not read: {}, error: {error}", format_path(source)),
        error.kind(),
      )
    })
  }

  /// Checks that a rewrite which changes nothing reproduces the source, normalized.
  pub(crate) fn ensure_chunk_copy_is_lossless(
    source: &Path,
    original: &[u8],
    reverted: &[u8],
    identity: &str,
  ) -> XrfResult {
    let expected: Vec<u8> = OgfNormalization::normalize_bytes(original)?;

    if reverted != expected {
      return Err(XrfError::invalid(format!(
        "Refused to patch {}, {} did not reproduce the source file, {} bytes original, {} bytes expected and {} bytes rewritten",
        format_path(source),
        identity,
        original.len(),
        expected.len(),
        reverted.len()
      )));
    }

    Ok(())
  }

  /// Returns the payload of a motion refs chunk without the bytes past its counted references.
  pub(crate) fn read_normalized_kinematics_payload<D: ChunkDataSource>(chunk: &ChunkReader<D>) -> XrfResult<Vec<u8>> {
    let trailing: usize = OgfKinematicsChunk::read(&mut chunk.clone(), chunk.id)?.trailing.len();
    let mut payload: Vec<u8> = Self::read_payload(chunk)?;

    payload.truncate(payload.len() - trailing);

    Ok(payload)
  }

  /// Returns a chunk's whole payload as stored, regardless of its reader's cursor.
  pub(crate) fn read_payload<D: ChunkDataSource>(chunk: &ChunkReader<D>) -> XrfResult<Vec<u8>> {
    let mut chunk: ChunkReader<D> = chunk.clone();

    chunk.reset_pos()?;
    chunk.read_remaining()
  }

  /// Appends a chunk holding `payload` to `buffer`.
  pub(crate) fn write_chunk(buffer: &mut Vec<u8>, id: u32, payload: &[u8]) -> XrfResult {
    ChunkWriter::write_framed(buffer, id, payload)?;

    Ok(())
  }
}
