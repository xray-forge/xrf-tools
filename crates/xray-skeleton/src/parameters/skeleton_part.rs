use xray_chunk::{ChunkDataSource, ChunkReadWrite, ChunkReadWriteList, ChunkReader, ChunkWriter, XrayRead, XrayWrite};
use xrf_bytes::FormatWidth;
use xrf_error::{XrfError, XrfResult};

use crate::parameters::SkeletonPartBone;

/// Bone partition, `CPartDef`: a named group of bones a motion can play on alone, such as the legs.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SkeletonPart {
  pub name: String,
  pub bones: Vec<SkeletonPartBone>,
}

impl SkeletonPart {
  /// Size of a partition with an empty name and no bones: the terminator and the count.
  const MIN_SERIALIZED_SIZE: u64 = 1 + 2;

  /// Size of a bone with an empty name: the terminator and the key run.
  const MIN_BONE_SIZE: u64 = 1 + 4;

  /// Lists the partition's bone names in order.
  pub fn list_bone_names(&self) -> impl Iterator<Item = &str> {
    self.bones.iter().map(|bone| bone.name.as_str())
  }

  /// Counts the bones of all `parts`, which is the number of key runs in each of their motions.
  pub fn count_bones(parts: &[Self]) -> usize {
    parts.iter().map(|it| it.bones.len()).sum()
  }
}

impl ChunkReadWriteList for SkeletonPart {
  fn read_list<D: ChunkDataSource>(reader: &mut ChunkReader<D>) -> XrfResult<Vec<Self>> {
    let count: u16 = reader.read_u16()?;
    let mut parts: Vec<Self> = reader.reserve_declared(count.into(), Self::MIN_SERIALIZED_SIZE, "skeleton parts")?;

    for _ in 0..count {
      parts
        .push(Self::read(reader).map_err(|error| XrfError::invalid(format!("Failed to read skeleton part: {error}")))?);
    }

    Ok(parts)
  }

  fn write_list(writer: &mut ChunkWriter, parts: &[Self]) -> XrfResult {
    writer.write_u16(u16::narrow(parts.len(), "skeleton parts")?)?;

    for part in parts {
      part
        .write(writer)
        .map_err(|error| XrfError::serialization(format!("Failed to write skeleton part: {error}")))?;
    }

    Ok(())
  }
}

impl ChunkReadWrite for SkeletonPart {
  fn read<D: ChunkDataSource>(reader: &mut ChunkReader<D>) -> XrfResult<Self> {
    let name: String = reader.read_w1251_string()?;
    let count: u16 = reader.read_u16()?;

    let mut bones: Vec<SkeletonPartBone> =
      reader.reserve_declared(count.into(), Self::MIN_BONE_SIZE, "skeleton part bones")?;

    for _ in 0..count {
      bones.push(SkeletonPartBone {
        name: reader.read_w1251_string()?,
        run: reader.read_u32()?,
      });
    }

    Ok(Self { name, bones })
  }

  fn write(&self, writer: &mut ChunkWriter) -> XrfResult {
    writer.write_w1251_string(&self.name)?;
    writer.write_u16(u16::narrow(self.bones.len(), "skeleton part bones")?)?;

    for bone in &self.bones {
      writer.write_w1251_string(&bone.name)?;
      writer.write_u32(bone.run)?;
    }

    Ok(())
  }
}

#[cfg(test)]
mod tests {
  use xray_chunk::{ChunkReadWrite, ChunkReadWriteList, ChunkReader, ChunkWriter, InMemoryChunkDataSource};
  use xrf_error::XrfResult;
  use xrf_testing::{FileSlice, GeneratedResources};

  use crate::parameters::{SkeletonPart, SkeletonPartBone};

  #[test]
  fn rejects_a_part_list_past_its_count_field() {
    let parts: Vec<SkeletonPart> = vec![
      SkeletonPart {
        name: String::new(),
        bones: Vec::new(),
      };
      65536
    ];

    let mut writer: ChunkWriter = ChunkWriter::new();

    assert_eq!(
      SkeletonPart::write_list(&mut writer, &parts)
        .expect_err("expect the part count to exceed its format field")
        .to_string(),
      "Invalid error: skeleton parts exceeds the u16 format limit"
    );
  }

  #[test]
  fn rejects_a_bone_list_past_its_count_field() {
    let part: SkeletonPart = SkeletonPart {
      name: String::from("part"),
      bones: vec![
        SkeletonPartBone {
          name: String::new(),
          run: 0
        };
        65536
      ],
    };

    let mut writer: ChunkWriter = ChunkWriter::new();

    assert_eq!(
      part
        .write(&mut writer)
        .expect_err("expect the bone count to exceed its format field")
        .to_string(),
      "Invalid error: skeleton part bones exceeds the u16 format limit"
    );
  }

  #[test]
  fn test_read_write_list() -> XrfResult {
    let mut writer: ChunkWriter = ChunkWriter::new();
    let filename: String = GeneratedResources::sample_name(file!(), "read_write_list.chunk");

    let original: Vec<SkeletonPart> = vec![
      SkeletonPart {
        name: String::from("default"),
        bones: vec![SkeletonPartBone {
          name: String::from("bip01"),
          run: 0,
        }],
      },
      SkeletonPart {
        name: String::from("right_hand"),
        bones: vec![
          SkeletonPartBone {
            name: String::from("r_hand"),
            run: 1,
          },
          SkeletonPartBone {
            name: String::from("lead_gun"),
            run: 2,
          },
        ],
      },
    ];

    SkeletonPart::write_list(&mut writer, &original)?;

    writer.flush_chunk_into(&mut GeneratedResources::overwrite(&filename)?, 0)?;

    let file: FileSlice = GeneratedResources::open_slice(&filename)?;
    let mut reader: ChunkReader = ChunkReader::from_slice(file)?.read_child_by_index(0)?;

    assert_eq!(SkeletonPart::read_list(&mut reader)?, original);

    Ok(())
  }

  #[test]
  fn rejects_part_count_larger_than_the_chunk_before_reserving_it() -> XrfResult {
    let mut reader: ChunkReader<InMemoryChunkDataSource> = ChunkReader::from_bytes(&[255, 255])?;

    let error: String = SkeletonPart::read_list(&mut reader)
      .expect_err("expect the declared part count to exceed the chunk")
      .to_string();

    assert!(
      error.contains("skeleton parts declares 65535 entries"),
      "Unexpected error: {error}"
    );

    Ok(())
  }

  #[test]
  fn rejects_part_bone_count_larger_than_the_chunk_before_reserving_it() -> XrfResult {
    // An empty name, then a count the payload cannot hold.
    let mut reader: ChunkReader<InMemoryChunkDataSource> = ChunkReader::from_bytes(&[0, 255, 255])?;

    let error: String = SkeletonPart::read(&mut reader)
      .expect_err("expect the declared bone count to exceed the chunk")
      .to_string();

    assert!(
      error.contains("skeleton part bones declares 65535 entries"),
      "Unexpected error: {error}"
    );

    Ok(())
  }
}
