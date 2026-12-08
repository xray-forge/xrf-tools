use xrf_chunk::{CHUNK_HEADER_SIZE, CHUNK_ID_MASK, ChunkDataSource, ChunkReader, ChunkTrailing, XrayBytes};
use xrf_error::XrfResult;
use xrf_text::XrayEncoding;

use crate::chunks::skeleton::ogf_kinematics_chunk::OgfKinematicsChunk;
use crate::chunks::skeleton::ogf_lods_chunk::OgfLodsChunk;
use crate::residue::ogf_chunk_access::OgfChunkAccess;
use crate::residue::ogf_residue_cause::OgfResidueCause;

/// Where a visual departs from a well-formed root chunk tree in a way the engine's loader does not notice.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OgfResidue {
  /// Offset of the first residue byte from the start of the file, or of the chunk header whose size is wrong.
  pub position: u64,
  /// The bytes the engine never reads, none for a size the payload contradicts.
  pub bytes: Vec<u8>,
  pub cause: OgfResidueCause,
}

impl OgfResidue {
  /// Explains trailing bytes, or returns the error a strict walk would have raised on them.
  pub(super) fn account_for<D: ChunkDataSource>(
    reader: &ChunkReader<D>,
    chunks: &mut Vec<ChunkReader<D>>,
    trailing: ChunkTrailing<D>,
  ) -> XrfResult<Self> {
    let ChunkTrailing {
      position,
      size,
      mut data,
      error,
    } = trailing;

    let mut bytes: Vec<u8> = vec![0; usize::try_from(size).unwrap_or(usize::MAX)];

    if data.read_exact(&mut bytes).is_err() {
      return Err(error);
    }

    if size < CHUNK_HEADER_SIZE {
      return Ok(Self {
        position,
        bytes,
        cause: OgfResidueCause::TrailingFragment,
      });
    }

    if let Some(path) = Self::read_split_motion_ref(chunks, &bytes) {
      return Ok(Self {
        position,
        bytes,
        cause: OgfResidueCause::SplitMotionRef { path },
      });
    }

    if let Some(residue) = Self::widen_understated_motion_refs(reader, chunks, position + size) {
      return Ok(residue);
    }

    if let Some(residue) = Self::clip_overstated_last_chunk(reader, chunks, position, &bytes) {
      return Ok(residue);
    }

    Self::skip_unread_trailing_chunk(position, bytes).ok_or(error)
  }

  /// The motion reference path these bytes complete, when they complete one past the count the loader reads.
  fn read_split_motion_ref<D: ChunkDataSource>(chunks: &[ChunkReader<D>], bytes: &[u8]) -> Option<String> {
    let last: &ChunkReader<D> = chunks.last()?;

    if !OgfKinematicsChunk::is_chunk_id(last.id) {
      return None;
    }

    let kinematics: OgfKinematicsChunk = OgfKinematicsChunk::read(&mut last.clone(), last.id).ok()?;

    if kinematics.trailing.is_empty() {
      return None;
    }

    let mut combined: Vec<u8> = kinematics.trailing;

    combined.extend_from_slice(bytes);

    // Exactly one NUL-terminated string: a terminator at the very end and nowhere before it. Two paths, or none,
    // describe something this rule has not been shown and must not guess at.
    let (terminator, path) = combined.split_last()?;

    if *terminator != 0 || path.is_empty() || path.contains(&0) {
      return None;
    }

    XrayEncoding::WINDOWS_1251.decode_field(path).ok()
  }

  /// Widens a last motion refs chunk whose counted references run on past its declared size to the end of the file,
  /// which is where `CKinematicsAnimated::Load`'s `r_stringZ` reads them from (`SkeletonAnimated.cpp`).
  ///
  /// Only when the declared size cannot hold the count, and the references end exactly where the file does: anything
  /// after them would be bytes nothing accounts for.
  fn widen_understated_motion_refs<D: ChunkDataSource>(
    reader: &ChunkReader<D>,
    chunks: &mut [ChunkReader<D>],
    end: u64,
  ) -> Option<Self> {
    let last: &mut ChunkReader<D> = chunks.last_mut()?;

    if !OgfKinematicsChunk::is_chunk_id(last.id) || OgfKinematicsChunk::read(&mut last.clone(), last.id).is_ok() {
      return None;
    }

    let widened: ChunkReader<D> = ChunkReader {
      id: last.id,
      size: end - last.position,
      position: last.position,
      data: reader.data.slice(last.position..end),
    };

    if !OgfKinematicsChunk::read(&mut widened.clone(), widened.id)
      .ok()?
      .trailing
      .is_empty()
    {
      return None;
    }

    let declared: u32 = u32::try_from(last.size).ok()?;
    let header: u64 = last.position - CHUNK_HEADER_SIZE;

    *last = widened;

    Some(Self {
      position: header,
      bytes: Vec::new(),
      cause: OgfResidueCause::UnderstatedMotionRefs { declared },
    })
  }

  /// Clips a last chunk that declares more than the file holds to the bytes it holds, where the engine never reads
  /// past them:
  ///
  /// - motion refs ending exactly at the file's end, which `CKinematicsAnimated::Load` reads off the visual's own
  ///   reader whatever the size says;
  /// - LODs whose line ends within the file, where `CKinematics::Load`'s `r_string` stops.
  ///
  /// Any other chunk cut short stays refused as a truncated file.
  fn clip_overstated_last_chunk<D: ChunkDataSource>(
    reader: &ChunkReader<D>,
    chunks: &mut Vec<ChunkReader<D>>,
    position: u64,
    bytes: &[u8],
  ) -> Option<Self> {
    let chunk_id: u32 = XrayBytes::read_u32(bytes.get(..4)?) & CHUNK_ID_MASK;
    let declared: u32 = XrayBytes::read_u32(bytes.get(4..8)?);
    let payload: u64 = bytes.len() as u64 - CHUNK_HEADER_SIZE;

    if u64::from(declared) <= payload {
      return None;
    }

    let start: u64 = position + CHUNK_HEADER_SIZE;
    let clipped: ChunkReader<D> = ChunkReader {
      id: chunk_id,
      size: payload,
      position: start,
      data: reader.data.slice(start..start + payload),
    };
    let cause: OgfResidueCause = if OgfKinematicsChunk::is_chunk_id(chunk_id) {
      OgfKinematicsChunk::read(&mut clipped.clone(), chunk_id)
        .ok()?
        .trailing
        .is_empty()
        .then_some(OgfResidueCause::OverstatedMotionRefs { declared })?
    } else if chunk_id == OgfLodsChunk::CHUNK_ID {
      bytes[CHUNK_HEADER_SIZE as usize..]
        .iter()
        .any(|byte| matches!(byte, b'\r' | b'\n'))
        .then_some(OgfResidueCause::OverstatedLods { declared })?
    } else {
      return None;
    };

    chunks.push(clipped);

    Some(Self {
      position,
      bytes: Vec::new(),
      cause,
    })
  }

  /// Bytes after the last chunk headed by an id no loader reads, which `find_chunk` skips by a size past the file's end.
  fn skip_unread_trailing_chunk(position: u64, bytes: Vec<u8>) -> Option<Self> {
    let id: u32 = XrayBytes::read_u32(bytes.get(..4)?);

    OgfChunkAccess::of(id & CHUNK_ID_MASK).is_none().then_some(Self {
      position,
      bytes,
      cause: OgfResidueCause::UnreadTrailingChunk { id },
    })
  }
}
