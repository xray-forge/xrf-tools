use std::path::Path;
use std::sync::Arc;

use xrf_chunk::{ChunkDataSource, ChunkReadWrite, ChunkReader, ChunkWriter, InMemoryChunkDataSource};
use xrf_error::{XrfError, XrfResult};
use xrf_fs::{StagedFile, format_path};

use crate::chunks::mesh::ogf_children_chunk::OgfChildrenChunk;
use crate::chunks::skeleton::ogf_kinematics_chunk::OgfKinematicsChunk;
use crate::chunks::visual::ogf_texture_chunk::OgfTextureChunk;
use crate::ogf_file::OgfFile;
use crate::patch::ogf_raw_patch::OgfRawPatch;
use crate::patch::ogf_refs_patch_report::OgfRefsPatchReport;
use crate::patch::ogf_texture_rename::OgfTextureRename;
use crate::residue::OgfNormalization;
use crate::residue::ogf_root_chunks::OgfRootChunks;

/// Editing operations over the texture refs of an ogf file.
pub struct OgfTextureRefsProcessor;

impl OgfTextureRefsProcessor {
  /// Rename a texture reference of an ogf file, verifying the result before letting it survive.
  pub fn patch_texture_refs_to_path(
    source: &Path,
    destination: &Path,
    from: &str,
    to: &str,
    is_dry_run: bool,
  ) -> XrfResult<OgfRefsPatchReport> {
    let original: Arc<Vec<u8>> = Arc::new(OgfRawPatch::read_source(source)?);
    let existing: Vec<String> = Self::read_texture_refs(&original)?;

    Self::assert_chunk_copy_is_lossless(source, &original, from)?;

    let OgfTextureRename { bytes, patched_count } =
      Self::write_texture_refs(ChunkReader::from_shared(Arc::clone(&original))?, from, to)?;
    let patched: Arc<Vec<u8>> = Arc::new(bytes);

    if patched_count == 0 {
      return Err(XrfError::invalid(format!(
        "Refused to patch {}, no texture reference matched '{}', found {:?}",
        format_path(source),
        from,
        existing
      )));
    }

    Self::assert_patched_refs_match(source, &patched, from, to)?;

    let report: OgfRefsPatchReport = OgfRefsPatchReport {
      original_size: original.len(),
      patched_size: patched.len(),
      patched_count,
      discarded_size: original
        .len()
        .saturating_sub(OgfNormalization::normalize_bytes(&original)?.len()),
      is_dry_run,
      previous_refs: existing,
    };

    if !is_dry_run {
      StagedFile::write_creating_directories(destination, &patched)?;
    }

    Ok(report)
  }

  /// Rename texture references of the ogf file `reader` opens, copying every other chunk verbatim.
  pub(crate) fn write_texture_refs(
    mut reader: ChunkReader<InMemoryChunkDataSource>,
    from: &str,
    to: &str,
  ) -> XrfResult<OgfTextureRename> {
    let mut chunks: Vec<ChunkReader<InMemoryChunkDataSource>> = OgfRootChunks::read(&mut reader)?.chunks;
    let mut bytes: Vec<u8> = Vec::new();
    let mut patched_count: u32 = 0;

    for chunk in &mut chunks {
      let payload: Vec<u8> = if chunk.id == OgfChildrenChunk::CHUNK_ID {
        Self::rename_children_texture_refs(chunk, from, to, &mut patched_count)?
      } else if OgfKinematicsChunk::is_chunk_id(chunk.id) {
        OgfRawPatch::read_normalized_kinematics_payload(chunk)?
      } else {
        OgfRawPatch::read_payload(chunk)?
      };

      OgfRawPatch::write_chunk(&mut bytes, chunk.id, &payload)?;
    }

    Ok(OgfTextureRename { bytes, patched_count })
  }

  /// Rebuild a children container payload, renaming texture references inside each nested object.
  fn rename_children_texture_refs<D: ChunkDataSource>(
    chunk: &mut ChunkReader<D>,
    from: &str,
    to: &str,
    patched_count: &mut u32,
  ) -> XrfResult<Vec<u8>> {
    chunk.reset_pos()?;

    let mut buffer: Vec<u8> = Vec::new();

    for mut nested in chunk.read_children()? {
      let mut nested_buffer: Vec<u8> = Vec::new();

      for mut inner in nested.read_children()? {
        let payload: Vec<u8> = if inner.id == OgfTextureChunk::CHUNK_ID {
          let texture: OgfTextureChunk = OgfTextureChunk::read(&mut inner)?;

          let renamed: OgfTextureChunk = if texture.texture_name == from {
            *patched_count += 1;

            OgfTextureChunk {
              texture_name: String::from(to),
              ..texture
            }
          } else {
            texture
          };

          let mut texture_writer: ChunkWriter = ChunkWriter::new();

          renamed.write(&mut texture_writer)?;
          texture_writer.into_bytes()
        } else {
          inner.reset_pos()?;
          inner.read_remaining()?
        };

        ChunkWriter::write_framed(&mut nested_buffer, inner.id, &payload)?;
      }

      ChunkWriter::write_framed(&mut buffer, nested.id, &nested_buffer)?;
    }

    Ok(buffer)
  }

  /// Guard that a rename which changes nothing reproduces the source file, normalized.
  fn assert_chunk_copy_is_lossless(source: &Path, original: &Arc<Vec<u8>>, from: &str) -> XrfResult {
    let reverted: OgfTextureRename =
      Self::write_texture_refs(ChunkReader::from_shared(Arc::clone(original))?, from, from)?;

    OgfRawPatch::assert_chunk_copy_is_lossless(
      source,
      original,
      &reverted.bytes,
      "renaming a texture reference to itself",
    )
  }

  /// Verify the patched bytes name the new reference and no longer name the old one.
  fn assert_patched_refs_match(source: &Path, patched: &Arc<Vec<u8>>, from: &str, to: &str) -> XrfResult {
    let patched_refs: Vec<String> = Self::read_texture_refs(patched)?;

    if patched_refs.iter().any(|it| it == from) {
      return Err(XrfError::invalid(format!(
        "Patched {} still names '{}', refs are {:?}",
        format_path(source),
        from,
        patched_refs
      )));
    }

    if !patched_refs.iter().any(|it| it == to) {
      return Err(XrfError::invalid(format!(
        "Patched {} does not name '{}', refs are {:?}",
        format_path(source),
        to,
        patched_refs
      )));
    }

    Ok(())
  }

  /// The texture of every nested child of the visual `bytes` hold, read whole so a visual that does not read is never
  /// patched or left behind.
  fn read_texture_refs(bytes: &Arc<Vec<u8>>) -> XrfResult<Vec<String>> {
    let file: OgfFile = OgfFile::read_from_chunk(&mut ChunkReader::from_shared(Arc::clone(bytes))?)?;

    Ok(
      file
        .children
        .map(|children| {
          children
            .nested
            .into_iter()
            .filter_map(|child| child.texture.map(|texture| texture.texture_name))
            .collect()
        })
        .unwrap_or_default(),
    )
  }
}
