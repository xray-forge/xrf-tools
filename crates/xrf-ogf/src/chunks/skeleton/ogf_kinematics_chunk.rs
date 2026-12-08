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

  /// Whether a chunk of `chunk_id` holds motion references, in either layout.
  pub const fn is_chunk_id(chunk_id: u32) -> bool {
    chunk_id == Self::CHUNK_ID || chunk_id == Self::CHUNK_ID_OLD
  }
}

impl OgfKinematicsChunk {
  /// What a legacy chunk's one string separates its references with.
  const LEGACY_SEPARATOR: char = ',';

  /// The references a legacy chunk's string lists, as `CKinematicsAnimated::Load` takes them: `_GetItemCount` counts
  /// one per separator, stopping at the first doubled one, and one more when text follows the last; `_GetItem` reads
  /// each between separators and trims what is at or below a space from both ends.
  fn split_legacy_refs(text: &str) -> Vec<String> {
    let items: Vec<&str> = text.split(Self::LEGACY_SEPARATOR).collect();
    let mut count: usize = 0;
    // The item after the last separator counted, where the text `_GetItemCount` asks a length of starts.
    let mut rest: usize = 0;

    for (index, item) in items.iter().enumerate().skip(1) {
      count += 1;
      rest = index;

      if item.is_empty() && index + 1 < items.len() {
        break;
      }
    }

    if rest + 1 < items.len() || !items[rest].is_empty() {
      count += 1;
    }

    items
      .iter()
      .take(count)
      .map(|item| String::from(item.trim_matches(|character: char| character <= ' ')))
      .collect()
  }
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
      motion_refs = Self::split_legacy_refs(&reader.read_w1251_string()?);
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

  /// Writes the chunk back as read, trailing bytes included; a legacy chunk joins its references with commas, so one
  /// whose list carried spaces around them writes without them.
  pub fn write(&self, writer: &mut ChunkWriter) -> XrfResult {
    if self.source_chunk_id == Self::CHUNK_ID {
      writer.write_u32(u32::narrow(self.motion_refs.len(), "ogf motion refs")?)?;

      for motion_ref in &self.motion_refs {
        writer.write_w1251_string(motion_ref)?;
      }
    } else {
      if self
        .motion_refs
        .iter()
        .any(|motion_ref| motion_ref.contains(Self::LEGACY_SEPARATOR))
      {
        return Err(XrfError::invalid(
          "A legacy motion refs chunk joins its references with commas, so none may contain one",
        ));
      }

      writer.write_w1251_string(&self.motion_refs.join(","))?;
    }

    writer.write_all(&self.trailing)?;

    Ok(())
  }
}

#[cfg(test)]
mod tests {
  use xrf_chunk::{ChunkReader, ChunkWriter, InMemoryChunkDataSource};
  use xrf_error::XrfResult;

  use super::OgfKinematicsChunk;

  fn read_legacy(text: &str) -> XrfResult<Vec<String>> {
    let mut bytes: Vec<u8> = text.as_bytes().to_vec();

    bytes.push(0);

    let mut reader: ChunkReader<InMemoryChunkDataSource> = ChunkReader::from_bytes(&bytes)?;

    Ok(OgfKinematicsChunk::read(&mut reader, OgfKinematicsChunk::CHUNK_ID_OLD)?.motion_refs)
  }

  #[test]
  fn reads_a_legacy_list_as_the_engine_splits_it() -> XrfResult {
    for (text, expected) in [
      ("actors\\stalker_animation", vec!["actors\\stalker_animation"]),
      ("a, b ,\tc", vec!["a", "b", "c"]),
      // A trailing separator adds no item; a doubled one ends the count with the empty item before it.
      ("a,b,", vec!["a", "b"]),
      ("a,,b", vec!["a", ""]),
      ("a,,", vec!["a", ""]),
      (",a", vec!["", "a"]),
      ("", vec![]),
    ] {
      assert_eq!(read_legacy(text)?, expected, "expect {text:?} split as `_GetItem` does");
    }

    Ok(())
  }

  #[test]
  fn writes_a_legacy_list_joined_and_refuses_a_reference_holding_its_separator() -> XrfResult {
    let chunk = |refs: &[&str]| OgfKinematicsChunk {
      source_chunk_id: OgfKinematicsChunk::CHUNK_ID_OLD,
      motion_refs: refs.iter().map(|it| String::from(*it)).collect(),
      trailing: Vec::new(),
    };
    let mut writer: ChunkWriter = ChunkWriter::new();

    chunk(&["a", "b"]).write(&mut writer)?;

    assert_eq!(writer.into_bytes(), b"a,b\0");
    assert!(chunk(&["a,b"]).write(&mut ChunkWriter::new()).is_err());

    Ok(())
  }
}
