use std::io::Write;

use xray_chunk::{ChunkDataSource, ChunkReader, ChunkWriter};
use xrf_error::{XrfError, XrfResult};

use crate::bank::SkeletonMotion;
use crate::motions::{SkeletonMotionPayload, SkeletonMotionsChunk};
use crate::parameters::{SkeletonMotionParametersChunk, SkeletonPart};

/// Motion bank, `motions_value`: the bone partitions and every motion in ordinal order.
///
/// An `.omf` holds only a bank, and a skinned OGF may embed one. Both store the parameters (`OGF_S_SMPARAMS`) and the
/// payloads (`OGF_S_MOTIONS`) as separate chunks, which are paired here by ordinal as `motions_value::load` does.
#[derive(Clone, Debug, PartialEq)]
pub struct SkeletonMotionBank {
  /// Version of the parameters chunk, at most [`Self::MAXIMUM_VERSION`].
  pub version: u16,
  pub parts: Vec<SkeletonPart>,
  pub motions: Vec<SkeletonMotion>,
}

impl SkeletonMotionBank {
  /// Id of the payloads chunk, `OGF_S_MOTIONS`.
  pub const MOTIONS_CHUNK_ID: u32 = 14;

  /// Id of the parameters chunk, `OGF_S_SMPARAMS`.
  pub const PARAMETERS_CHUNK_ID: u32 = 15;

  /// Newest parameters version, `xrOGF_SMParamsVersion`. Every version up to it shares one layout, which only marks
  /// extend ([`crate::SkeletonMotionDefinition::MARKS_VERSION`]).
  pub const MAXIMUM_VERSION: u16 = 4;

  /// Maximum number of partitions, `MAX_PARTS` (`SkeletonMotionDefs.hpp:6`). `CPartition` holds a fixed array of four,
  /// and `motions_value::load` would write past it for a fifth.
  pub const MAXIMUM_PARTS: usize = 4;

  /// Exclusive limit on the number of motions. A motion id holds the index in 14 bits beside a 2-bit slot, and
  /// `motions_value::load` verifies the count against it (`xrCore/Animation/SkeletonMotions.cpp`).
  pub const MAXIMUM_MOTIONS: usize = 0x3FFF;

  /// Reads a bank from `chunks`, which must hold both of its chunks, as an `.omf` does.
  ///
  /// # Errors
  ///
  /// Returns an error when either chunk is absent or does not read, or they hold different numbers of motions.
  pub fn read_from_chunks<D: ChunkDataSource>(chunks: &[ChunkReader<D>]) -> XrfResult<Self> {
    Self::read_from(
      ChunkReader::find_required_by_id(chunks, Self::PARAMETERS_CHUNK_ID)?,
      ChunkReader::find_required_by_id(chunks, Self::MOTIONS_CHUNK_ID)?,
    )
  }

  /// Reads the bank embedded in a skinned OGF's `chunks`, or `None` when they hold neither of its chunks.
  ///
  /// # Errors
  ///
  /// Returns an error when only one chunk is present, either does not read, or they hold different numbers of motions.
  pub fn read_embedded_from_chunks<D: ChunkDataSource>(chunks: &[ChunkReader<D>]) -> XrfResult<Option<Self>> {
    match (
      ChunkReader::find_optional_by_id(chunks, Self::PARAMETERS_CHUNK_ID),
      ChunkReader::find_optional_by_id(chunks, Self::MOTIONS_CHUNK_ID),
    ) {
      (Some(parameters), Some(motions)) => Self::read_from(parameters, motions).map(Some),
      (None, None) => Ok(None),
      (None, Some(_)) => Err(XrfError::invalid(
        "Skeleton motion payloads are stored without their definitions",
      )),
      (Some(_), None) => Err(XrfError::invalid(
        "Skeleton motion definitions are stored without their payloads",
      )),
    }
  }

  fn read_from<D: ChunkDataSource>(mut parameters: ChunkReader<D>, mut motions: ChunkReader<D>) -> XrfResult<Self> {
    let parameters: SkeletonMotionParametersChunk = SkeletonMotionParametersChunk::read(&mut parameters)
      .map_err(|error| XrfError::invalid(format!("Failed to read skeleton motion parameters: {error}")))?;
    let payloads: Vec<SkeletonMotionPayload> = SkeletonMotionsChunk::read(&mut motions)
      .map_err(|error| XrfError::invalid(format!("Failed to read skeleton motion payloads: {error}")))?;

    if parameters.definitions.len() != payloads.len() {
      return Err(XrfError::invalid(format!(
        "Skeleton motion bank defines {} motions but stores {} payloads",
        parameters.definitions.len(),
        payloads.len()
      )));
    }

    Ok(Self {
      version: parameters.version,
      parts: parameters.parts,
      motions: parameters
        .definitions
        .into_iter()
        .zip(payloads)
        .map(|(definition, payload)| SkeletonMotion { definition, payload })
        .collect(),
    })
  }

  /// Writes the payloads chunk, then the parameters chunk, in the SDK's export order.
  ///
  /// # Errors
  ///
  /// Returns an error when the bank holds more motions or partitions than the engine addresses, partitions that do not
  /// key each run once, a version past [`Self::MAXIMUM_VERSION`], or marks its version cannot carry.
  pub fn write_to(&self, writer: &mut dyn Write) -> XrfResult {
    let mut chunk: ChunkWriter = ChunkWriter::new();

    SkeletonMotionsChunk::write(&mut chunk, &self.motions)?;
    chunk.flush_chunk_into(writer, Self::MOTIONS_CHUNK_ID)?;

    let mut chunk: ChunkWriter = ChunkWriter::new();

    SkeletonMotionParametersChunk::write(&mut chunk, self)?;
    chunk.flush_chunk_into(writer, Self::PARAMETERS_CHUNK_ID)?;

    Ok(())
  }

  /// Returns the total number of bones in the partitions, which is the number of key runs in each payload.
  pub fn get_bones_count(&self) -> usize {
    SkeletonPart::count_bones(&self.parts)
  }

  /// Lists the bone names, partition by partition.
  pub fn list_bone_names(&self) -> impl Iterator<Item = &str> {
    self.parts.iter().flat_map(SkeletonPart::list_bone_names)
  }

  /// Lists the motion names in ordinal order.
  pub fn list_motion_names(&self) -> impl Iterator<Item = &str> {
    self.motions.iter().map(SkeletonMotion::get_name)
  }

  /// Finds the first motion named `name`, compared as stored.
  pub fn find_motion(&self, name: &str) -> Option<&SkeletonMotion> {
    self.motions.iter().find(|motion| motion.get_name() == name)
  }

  /// Counts the motions whose payload label differs from their name.
  pub fn count_diverging_labels(&self) -> usize {
    self
      .motions
      .iter()
      .filter(|motion| motion.has_diverging_label())
      .count()
  }
}

#[cfg(test)]
mod tests {
  use xray_chunk::{ChunkReader, ChunkWriter, InMemoryChunkDataSource};
  use xrf_error::XrfResult;

  use crate::bank::{SkeletonMotion, SkeletonMotionBank};
  use crate::motions::{SkeletonMotionPayload, SkeletonMotionsChunk};
  use crate::parameters::{SkeletonMotionDefinition, SkeletonMotionParametersChunk, SkeletonPart, SkeletonPartBone};

  fn motion(name: &str, label: &str) -> SkeletonMotion {
    SkeletonMotion {
      definition: SkeletonMotionDefinition {
        name: String::from(name),
        ..SkeletonMotionDefinition::new_mock(Vec::new())
      },
      payload: SkeletonMotionPayload {
        label: String::from(label),
        count: 1,
        keys: vec![1, 2, 3],
      },
    }
  }

  fn bank(motions: Vec<SkeletonMotion>) -> SkeletonMotionBank {
    SkeletonMotionBank {
      version: SkeletonMotionBank::MAXIMUM_VERSION,
      parts: vec![SkeletonPart {
        name: String::from("default"),
        bones: vec![
          SkeletonPartBone {
            name: String::from("bip01"),
            run: 0,
          },
          SkeletonPartBone {
            name: String::from("bip01_spine"),
            run: 1,
          },
        ],
      }],
      motions,
    }
  }

  fn root_chunks(bytes: &[u8]) -> XrfResult<Vec<ChunkReader<InMemoryChunkDataSource>>> {
    ChunkReader::from_bytes(bytes)?.read_children()
  }

  #[test]
  fn writes_payloads_then_parameters_and_reads_them_back_paired() -> XrfResult {
    let original: SkeletonMotionBank = bank(vec![motion("idle", "idle"), motion("draw", "draw")]);
    let mut bytes: Vec<u8> = Vec::new();

    original.write_to(&mut bytes)?;

    let chunks = root_chunks(&bytes)?;

    assert_eq!(chunks.iter().map(|it| it.id).collect::<Vec<u32>>(), [14, 15]);
    assert_eq!(SkeletonMotionBank::read_from_chunks(&chunks)?, original);
    assert_eq!(SkeletonMotionBank::read_embedded_from_chunks(&chunks)?, Some(original));

    Ok(())
  }

  #[test]
  fn pairs_by_ordinal_rather_than_by_the_definitions_motion_field() -> XrfResult {
    let mut first: SkeletonMotion = motion("idle", "idle");
    let mut second: SkeletonMotion = motion("draw", "draw");

    // Shipped banks carry ids that match no payload index; `motions_value::load` never reads them.
    first.definition.motion = 50_992;
    second.definition.motion = 0;

    let mut bytes: Vec<u8> = Vec::new();

    bank(vec![first, second]).write_to(&mut bytes)?;

    let read: SkeletonMotionBank = SkeletonMotionBank::read_from_chunks(&root_chunks(&bytes)?)?;

    assert_eq!(
      read
        .motions
        .iter()
        .map(|motion| (motion.get_name(), &*motion.payload.label))
        .collect::<Vec<(&str, &str)>>(),
      [("idle", "idle"), ("draw", "draw")]
    );

    Ok(())
  }

  #[test]
  fn reads_no_embedded_bank_from_chunks_holding_neither_half() -> XrfResult {
    assert_eq!(
      SkeletonMotionBank::read_embedded_from_chunks::<InMemoryChunkDataSource>(&[])?,
      None
    );

    Ok(())
  }

  #[test]
  fn refuses_one_half_of_a_bank() -> XrfResult {
    let mut payloads: ChunkWriter = ChunkWriter::new();

    SkeletonMotionsChunk::write(&mut payloads, &[motion("idle", "idle")])?;

    let mut bytes: Vec<u8> = Vec::new();

    payloads.flush_chunk_into(&mut bytes, SkeletonMotionBank::MOTIONS_CHUNK_ID)?;

    assert_eq!(
      SkeletonMotionBank::read_embedded_from_chunks(&root_chunks(&bytes)?)
        .unwrap_err()
        .to_string(),
      "Invalid error: Skeleton motion payloads are stored without their definitions"
    );

    Ok(())
  }

  #[test]
  fn refuses_definitions_and_payloads_that_do_not_pair() -> XrfResult {
    let mut payloads: ChunkWriter = ChunkWriter::new();
    let mut parameters: ChunkWriter = ChunkWriter::new();
    let mut bytes: Vec<u8> = Vec::new();

    SkeletonMotionsChunk::write(&mut payloads, &[motion("idle", "idle"), motion("draw", "draw")])?;
    SkeletonMotionParametersChunk::write(&mut parameters, &bank(vec![motion("idle", "idle")]))?;
    payloads.flush_chunk_into(&mut bytes, SkeletonMotionBank::MOTIONS_CHUNK_ID)?;
    parameters.flush_chunk_into(&mut bytes, SkeletonMotionBank::PARAMETERS_CHUNK_ID)?;

    assert_eq!(
      SkeletonMotionBank::read_from_chunks(&root_chunks(&bytes)?)
        .unwrap_err()
        .to_string(),
      "Invalid error: Skeleton motion bank defines 1 motions but stores 2 payloads"
    );

    Ok(())
  }

  #[test]
  fn names_resolve_through_definitions_and_labels_diverge_from_them() {
    let bank: SkeletonMotionBank = bank(vec![motion("idle", "IDLE"), motion("draw", "draw_old")]);

    assert_eq!(bank.list_motion_names().collect::<Vec<&str>>(), ["idle", "draw"]);
    assert_eq!(bank.list_bone_names().collect::<Vec<&str>>(), ["bip01", "bip01_spine"]);
    assert_eq!(bank.get_bones_count(), 2);
    assert_eq!(bank.find_motion("draw").map(|it| &*it.payload.label), Some("draw_old"));
    assert!(bank.find_motion("missing").is_none());
    assert_eq!(
      bank.count_diverging_labels(),
      1,
      "expect a label differing only in case to match"
    );
  }
}
