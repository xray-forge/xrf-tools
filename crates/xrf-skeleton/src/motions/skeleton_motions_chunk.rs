use xrf_chunk::{ChunkDataSource, ChunkReadWrite, ChunkReader, ChunkWriter, FormatWidth, XrayWrite};
use xrf_error::{XrfError, XrfResult};

use crate::bank::{SkeletonMotion, SkeletonMotionBank};
use crate::motions::SkeletonMotionPayload;

/// The motions chunk, `OGF_S_MOTIONS`: a count child, then each motion's payload in a child numbered from one.
pub(crate) struct SkeletonMotionsChunk;

impl SkeletonMotionsChunk {
  /// The child holding the motion count, ahead of the payloads numbered from one.
  const COUNT_CHUNK_ID: u32 = 0;

  fn ensure_count_fits(count: usize) -> XrfResult {
    if count >= SkeletonMotionBank::MAXIMUM_MOTIONS {
      return Err(XrfError::invalid(format!(
        "Skeleton motions chunk holds {count} motions, a motion id addresses fewer than {}",
        SkeletonMotionBank::MAXIMUM_MOTIONS
      )));
    }

    Ok(())
  }

  /// Reads the count, then each payload by its id, as `motions_value::load` finds them: child `n + 1` is motion `n`.
  ///
  /// # Errors
  ///
  /// Returns an error when the count child is not one `u32`, the count is more than a motion id addresses or is not the
  /// number of payload children, or a payload's child is absent or does not read.
  pub(crate) fn read<D: ChunkDataSource>(reader: &mut ChunkReader<D>) -> XrfResult<Vec<SkeletonMotionPayload>> {
    let chunks: Vec<ChunkReader<D>> = reader.read_children()?;
    let count: usize = ChunkReader::find_required_by_id(&chunks, Self::COUNT_CHUNK_ID)?.read_u32_payload()? as usize;

    Self::ensure_count_fits(count)?;

    XrfError::ensure_equal(chunks.len().saturating_sub(1), count, "Skeleton motion chunks")?;

    let mut payloads: Vec<SkeletonMotionPayload> = Vec::with_capacity(count);

    for index in 1..=count {
      payloads
        .push(ChunkReader::find_required_by_id(&chunks, u32::narrow(index, "skeleton motion chunk id")?)?.read_xr()?);
    }

    reader.ensure_read("Expect skeleton motions chunk to be ended")?;

    Ok(payloads)
  }

  /// Writes the count child, then each motion's payload in a child numbered from one.
  pub(crate) fn write(writer: &mut ChunkWriter, motions: &[SkeletonMotion]) -> XrfResult {
    Self::ensure_count_fits(motions.len())?;

    let mut count_writer: ChunkWriter = ChunkWriter::new();

    count_writer.write_u32(u32::narrow(motions.len(), "skeleton motions")?)?;
    count_writer.flush_chunk_into(writer, Self::COUNT_CHUNK_ID)?;

    for (index, motion) in motions.iter().enumerate() {
      let mut payload_writer: ChunkWriter = ChunkWriter::new();

      motion.payload.write(&mut payload_writer)?;
      payload_writer.flush_chunk_into(writer, u32::narrow(index + 1, "skeleton motion chunk id")?)?;
    }

    Ok(())
  }
}

#[cfg(test)]
mod tests {
  use xrf_chunk::{ChunkReadWrite, ChunkReader, ChunkWriter, InMemoryChunkDataSource, XrayWrite};
  use xrf_error::XrfResult;

  use crate::SkeletonMotionDefinition;
  use crate::bank::{SkeletonMotion, SkeletonMotionBank};
  use crate::motions::{SkeletonMotionPayload, SkeletonMotionsChunk};

  fn new_payload(label: &str) -> SkeletonMotionPayload {
    SkeletonMotionPayload {
      label: String::from(label),
      count: 1,
      keys: vec![0, 1, 2, 3],
    }
  }

  fn new_motion(label: &str) -> SkeletonMotion {
    SkeletonMotion {
      definition: SkeletonMotionDefinition::new_mock(Vec::new()),
      payload: new_payload(label),
    }
  }

  /// Reads a motions chunk whose children are laid out in the order given, each under its own id.
  fn read_children(children: Vec<(u32, ChunkWriter)>) -> XrfResult<Vec<SkeletonMotionPayload>> {
    let mut bytes: Vec<u8> = Vec::new();

    for (id, child) in children {
      child.flush_chunk_into(&mut bytes, id)?;
    }

    SkeletonMotionsChunk::read(&mut ChunkReader::<InMemoryChunkDataSource>::from_bytes(&bytes)?)
  }

  fn count_chunk(count: u32) -> XrfResult<ChunkWriter> {
    let mut writer: ChunkWriter = ChunkWriter::new();

    writer.write_u32(count)?;

    Ok(writer)
  }

  fn payload_chunk(label: &str) -> XrfResult<ChunkWriter> {
    let mut writer: ChunkWriter = ChunkWriter::new();

    new_payload(label).write(&mut writer)?;

    Ok(writer)
  }

  #[test]
  fn reads_each_payload_by_its_id_rather_than_its_position() -> XrfResult {
    // `motions_value::load` finds chunk `n + 1` for motion `n`, so a bank storing them out of order still loads in
    // id order.
    let payloads: Vec<SkeletonMotionPayload> = read_children(vec![
      (0, count_chunk(2)?),
      (2, payload_chunk("second")?),
      (1, payload_chunk("first")?),
    ])?;

    assert_eq!(payloads, vec![new_payload("first"), new_payload("second")]);

    Ok(())
  }

  #[test]
  fn refuses_a_bank_missing_a_motion_id() -> XrfResult {
    let error: String = read_children(vec![(0, count_chunk(1)?), (2, payload_chunk("orphan")?)])
      .expect_err("expect a missing motion chunk to be refused")
      .to_string();

    assert!(
      error.contains("Chunk with ID 1 was not found"),
      "Unexpected error: {error}"
    );

    Ok(())
  }

  #[test]
  fn refuses_more_motions_than_a_motion_id_addresses() {
    let motions: Vec<SkeletonMotion> = vec![new_motion("idle"); SkeletonMotionBank::MAXIMUM_MOTIONS];

    let error: String = SkeletonMotionsChunk::write(&mut ChunkWriter::new(), &motions)
      .expect_err("expect the motion count to exceed a motion id")
      .to_string();

    assert!(
      error.contains("a motion id addresses fewer than 16383"),
      "Unexpected error: {error}"
    );
  }

  #[test]
  fn writes_the_count_then_payloads_numbered_from_one() -> XrfResult {
    let mut writer: ChunkWriter = ChunkWriter::new();

    SkeletonMotionsChunk::write(&mut writer, &[new_motion("first"), new_motion("second")])?;

    let bytes: Vec<u8> = writer.flush_chunk_into_buffer(SkeletonMotionBank::MOTIONS_CHUNK_ID)?;
    let children: Vec<ChunkReader<InMemoryChunkDataSource>> = ChunkReader::from_bytes(&bytes)?
      .read_child_by_index(0)?
      .read_children()?;

    assert_eq!(children.iter().map(|it| it.id).collect::<Vec<u32>>(), [0, 1, 2]);

    Ok(())
  }
}
