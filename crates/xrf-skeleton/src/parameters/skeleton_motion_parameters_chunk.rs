use xrf_chunk::{ChunkDataSource, ChunkReader, ChunkWriter, XrayRead, XrayWrite};
use xrf_error::{XrfError, XrfResult};

use crate::bank::SkeletonMotionBank;
use crate::parameters::{SkeletonMotionDefinition, SkeletonPart};

/// The motion parameters chunk, `OGF_S_SMPARAMS`, as read: its version, the bone partitions and one definition per
/// motion. It is written from the bank its definitions pair into.
#[derive(Debug)]
pub(crate) struct SkeletonMotionParametersChunk {
  pub(crate) version: u16,
  pub(crate) parts: Vec<SkeletonPart>,
  pub(crate) definitions: Vec<SkeletonMotionDefinition>,
}

impl SkeletonMotionParametersChunk {
  /// Refuses partitions the engine cannot load: more than [`SkeletonMotionBank::MAXIMUM_PARTS`], or bone indices that
  /// are not each key run exactly once. `motions_value::load` hands run `i` to the bone stored with index `i`
  /// (`rm_bones`), so an index past the runs writes out of bounds, and a repeated one leaves another run with no bone.
  fn assert_parts(parts: &[SkeletonPart]) -> XrfResult {
    if parts.len() > SkeletonMotionBank::MAXIMUM_PARTS {
      return Err(XrfError::invalid(format!(
        "Skeleton motion parameters declare {} parts, the engine holds at most {}",
        parts.len(),
        SkeletonMotionBank::MAXIMUM_PARTS
      )));
    }

    let runs: usize = SkeletonPart::count_bones(parts);
    let mut is_assigned: Vec<bool> = vec![false; runs];

    for bone in parts.iter().flat_map(|part| &part.bones) {
      let Some(run) = usize::try_from(bone.run).ok().filter(|run| *run < runs) else {
        return Err(XrfError::invalid(format!(
          "Skeleton part bone '{}' is keyed by run {}, past the {runs} runs its partitions declare",
          bone.name, bone.run
        )));
      };

      if std::mem::replace(&mut is_assigned[run], true) {
        return Err(XrfError::invalid(format!(
          "Skeleton part bone '{}' is keyed by run {}, which another bone already is",
          bone.name, bone.run
        )));
      }
    }

    Ok(())
  }

  fn assert_version(version: u16, operation: &str) -> XrfResult {
    if version > SkeletonMotionBank::MAXIMUM_VERSION {
      return Err(XrfError::unsupported(format!(
        "Unexpected parameters version {version} on {operation}, only versions up to {} are implemented",
        SkeletonMotionBank::MAXIMUM_VERSION
      )));
    }

    Ok(())
  }

  pub(crate) fn read<D: ChunkDataSource>(reader: &mut ChunkReader<D>) -> XrfResult<Self> {
    let version: u16 = reader.read_u16()?;

    Self::assert_version(version, "read")?;

    let parts: Vec<SkeletonPart> = reader
      .read_xr_list()
      .map_err(|error| XrfError::invalid(format!("Failed to read skeleton parts: {error}")))?;

    Self::assert_parts(&parts)?;

    let definitions: Vec<SkeletonMotionDefinition> = SkeletonMotionDefinition::read_list(reader, version)
      .map_err(|error| XrfError::invalid(format!("Failed to read skeleton motion definitions: {error}")))?;

    reader.assert_read("Expect all data to be read from skeleton motion parameters chunk")?;

    Ok(Self {
      version,
      parts,
      definitions,
    })
  }

  pub(crate) fn write(writer: &mut ChunkWriter, bank: &SkeletonMotionBank) -> XrfResult {
    Self::assert_version(bank.version, "write")?;
    Self::assert_parts(&bank.parts)?;

    writer.write_u16(bank.version)?;

    writer
      .write_xr_list(&bank.parts)
      .map_err(|error| XrfError::serialization(format!("Failed to write skeleton parts: {error}")))?;

    SkeletonMotionDefinition::write_list(
      writer,
      bank.motions.iter().map(|motion| &motion.definition),
      bank.version,
    )
    .map_err(|error| XrfError::serialization(format!("Failed to write skeleton motion definitions: {error}")))?;

    Ok(())
  }
}

#[cfg(test)]
mod tests {
  use xrf_chunk::{ChunkReader, ChunkWriter, InMemoryChunkDataSource, XrayWrite};
  use xrf_error::XrfResult;

  use crate::bank::{SkeletonMotion, SkeletonMotionBank};
  use crate::motions::SkeletonMotionPayload;
  use crate::parameters::{SkeletonMotionDefinition, SkeletonMotionParametersChunk, SkeletonPart, SkeletonPartBone};

  fn part(name: &str, bones: &[(&str, u32)]) -> SkeletonPart {
    SkeletonPart {
      name: String::from(name),
      bones: bones
        .iter()
        .map(|(bone, run)| SkeletonPartBone {
          name: String::from(*bone),
          run: *run,
        })
        .collect(),
    }
  }

  fn bank(parts: Vec<SkeletonPart>) -> SkeletonMotionBank {
    SkeletonMotionBank {
      version: SkeletonMotionBank::MAXIMUM_VERSION,
      parts,
      motions: vec![SkeletonMotion {
        definition: SkeletonMotionDefinition::new_mock(Vec::new()),
        payload: SkeletonMotionPayload {
          label: String::from("ak74_draw"),
          count: 1,
          keys: Vec::new(),
        },
      }],
    }
  }

  fn write(bank: &SkeletonMotionBank) -> XrfResult<Vec<u8>> {
    let mut writer: ChunkWriter = ChunkWriter::new();

    SkeletonMotionParametersChunk::write(&mut writer, bank)?;

    Ok(writer.into_bytes())
  }

  /// Writes partitions without the writer's own check, as a tool that does not share it would.
  fn write_unchecked(parts: &[SkeletonPart]) -> XrfResult<Vec<u8>> {
    let mut writer: ChunkWriter = ChunkWriter::new();

    writer.write_u16(SkeletonMotionBank::MAXIMUM_VERSION)?;
    writer.write_xr_list(parts)?;
    SkeletonMotionDefinition::write_list(&mut writer, [].iter(), 4)?;

    Ok(writer.into_bytes())
  }

  fn read(bytes: &[u8]) -> XrfResult<SkeletonMotionParametersChunk> {
    SkeletonMotionParametersChunk::read(&mut ChunkReader::<InMemoryChunkDataSource>::from_bytes(bytes)?)
  }

  #[test]
  fn reads_back_partitions_whose_bones_are_keyed_out_of_partition_order() -> XrfResult {
    // The shape a three part human bank takes: each part lists its bones, and their runs interleave across parts.
    let original: SkeletonMotionBank = bank(vec![
      part("legs", &[("bip01", 0), ("bip01_l_thigh", 3)]),
      part("torso", &[("bip01_spine", 1)]),
      part("head", &[("bip01_head", 2)]),
    ]);
    let read: SkeletonMotionParametersChunk = read(&write(&original)?)?;

    assert_eq!(read.parts, original.parts);
    assert_eq!(read.definitions, [original.motions[0].definition.clone()]);
    assert_eq!(SkeletonPart::count_bones(&read.parts), 4);

    Ok(())
  }

  #[test]
  fn refuses_more_parts_than_the_engine_holds() -> XrfResult {
    let parts: Vec<SkeletonPart> = (0..5).map(|index| part("part", &[("bone", index)])).collect();
    let expected: &str = "Invalid error: Skeleton motion parameters declare 5 parts, the engine holds at most 4";

    assert_eq!(read(&write_unchecked(&parts)?).unwrap_err().to_string(), expected);
    assert_eq!(write(&bank(parts)).unwrap_err().to_string(), expected);

    Ok(())
  }

  #[test]
  fn refuses_a_bone_keyed_by_a_run_the_payload_does_not_hold() -> XrfResult {
    let parts: Vec<SkeletonPart> = vec![part("default", &[("bip01", 0), ("bip01_spine", 2)])];

    assert_eq!(
      read(&write_unchecked(&parts)?).unwrap_err().to_string(),
      "Invalid error: Skeleton part bone 'bip01_spine' is keyed by run 2, past the 2 runs its partitions declare"
    );

    Ok(())
  }

  #[test]
  fn refuses_two_bones_keyed_by_one_run() -> XrfResult {
    let parts: Vec<SkeletonPart> = vec![part("legs", &[("bip01", 0)]), part("torso", &[("bip01_spine", 0)])];

    assert_eq!(
      write(&bank(parts)).unwrap_err().to_string(),
      "Invalid error: Skeleton part bone 'bip01_spine' is keyed by run 0, which another bone already is"
    );

    Ok(())
  }
}
