use std::io::Write;

use xrf_chunk::{ChunkDataSource, ChunkReader, ChunkWriter, FormatWidth, XrayRead, XrayWrite};
use xrf_error::{XrfError, XrfResult};

#[derive(Debug)]
pub struct OgfKinematicsChunk {
  pub source_chunk_id: u32,
  pub motion_refs: Vec<String>,
  /// Bytes the declared chunk size covers but the count never reaches.
  pub trailing: Vec<u8>,
}

impl OgfKinematicsChunk {
  pub const CHUNK_ID: u32 = 24;
  pub const CHUNK_ID_OLD: u32 = 19;

  /// Both ids in the order `CKinematicsAnimated::Load` looks for them: the legacy chunk first, so a visual carrying
  /// both plays the legacy one's references.
  pub const CHUNK_IDS_BY_PRECEDENCE: [u32; 2] = [Self::CHUNK_ID_OLD, Self::CHUNK_ID];
}

// Not `ChunkReadWrite`: the layout depends on which of the two ids the chunk was stored under, which a record read
// cannot be told.
impl OgfKinematicsChunk {
  pub fn read<D: ChunkDataSource>(reader: &mut ChunkReader<D>, chunk_id: u32) -> XrfResult<Self> {
    let mut motion_refs: Vec<String> = Vec::new();

    if chunk_id == Self::CHUNK_ID {
      for _ in 0..reader.read_u32()? {
        motion_refs.push(reader.read_w1251_string()?);
      }
    } else {
      motion_refs.push(reader.read_w1251_string()?);
    }

    // No `assert_read` here, unlike every other payload parser: what the count does not reach is unread by the engine
    // too, so it is captured rather than refused. See the `trailing` field.
    let trailing: Vec<u8> = reader.read_remaining()?;

    Ok(Self {
      source_chunk_id: chunk_id,
      motion_refs,
      trailing,
    })
  }

  /// Writes the chunk back exactly as read, trailing bytes included.
  pub fn write(&self, writer: &mut ChunkWriter) -> XrfResult {
    if self.source_chunk_id == Self::CHUNK_ID {
      writer.write_u32(u32::narrow(self.motion_refs.len(), "ogf motion refs")?)?;

      for motion_ref in &self.motion_refs {
        writer.write_w1251_string(motion_ref)?;
      }
    } else {
      let [motion_ref] = self.motion_refs.as_slice() else {
        return Err(XrfError::invalid(
          "Motions ref chunk writing error, expected vector with 1 value",
        ));
      };

      writer.write_w1251_string(motion_ref)?;
    }

    writer.write_all(&self.trailing)?;

    Ok(())
  }
}
