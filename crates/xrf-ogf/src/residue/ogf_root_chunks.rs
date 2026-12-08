use xrf_chunk::{CHUNK_ID_COMPRESSED_MASK, CHUNK_ID_MASK, ChunkChildren, ChunkDataSource, ChunkReader};
use xrf_error::{XrfError, XrfResult};

use crate::residue::ogf_chunk_access::OgfChunkAccess;
use crate::residue::ogf_residue::OgfResidue;

/// A visual's root chunks as the engine reaches them, beside whatever a strict walk would have refused.
pub(crate) struct OgfRootChunks<D: ChunkDataSource> {
  pub chunks: Vec<ChunkReader<D>>,
  /// Where the bytes depart from a well-formed tree, `None` when they end on a well-formed chunk.
  pub residue: Option<OgfResidue>,
}

impl<D: ChunkDataSource> OgfRootChunks<D> {
  /// Walks the root chunks of the visual `reader` opens, accounting for whatever a strict walk would refuse.
  ///
  /// # Errors
  ///
  /// Returns the strict walk's error for bytes this cannot account for, and an unsupported error for a compressed
  /// chunk the engine would decompress.
  pub(crate) fn read(reader: &mut ChunkReader<D>) -> XrfResult<Self> {
    let ChunkChildren { mut chunks, trailing } = reader.read_children_with_trailing_including_compressed()?;

    Self::unmark_found_chunks(&mut chunks)?;

    let residue: Option<OgfResidue> = match trailing {
      Some(trailing) => Some(OgfResidue::account_for(reader, &mut chunks, trailing)?),
      None => None,
    };

    Ok(Self { chunks, residue })
  }

  /// Drops the compression mark from every chunk the engine finds, which ignores it.
  fn unmark_found_chunks(chunks: &mut [ChunkReader<D>]) -> XrfResult {
    for chunk in chunks
      .iter_mut()
      .filter(|chunk| chunk.id & CHUNK_ID_COMPRESSED_MASK != 0)
    {
      let id: u32 = chunk.id & CHUNK_ID_MASK;

      match OgfChunkAccess::of(id) {
        Some(OgfChunkAccess::Sized | OgfChunkAccess::Found) => chunk.id = id,
        Some(OgfChunkAccess::Opened) => {
          return Err(XrfError::unsupported(format!(
            "Compressed ogf chunk {id} at position {}, which the engine decompresses as it opens it",
            chunk.position
          )));
        }
        // No loader reads it, so the mark changes nothing.
        None => {}
      }
    }

    Ok(())
  }
}
