use xray_chunk::{ChunkLayout, ChunkReader, ChunkSequence, ChunkWriter, InMemoryChunkDataSource};
use xrf_error::{XrfError, XrfResult};

use crate::level::editable_level_guid::EditableLevelGuid;
use crate::tool::ai_map::editable_ai_map_tool::EditableAiMapTool;
use crate::tool::detail_object::editable_detail_object_tool::EditableDetailObjectTool;
use crate::tool::wallmark::editable_wallmark_tool::EditableWallmarkTool;

/// Part of a tool saved as chunks (`EScene::SaveLTX`): the scene's GUID and the tool's stream.
///
/// The stream is kept as bytes, which [`EditableAiMapTool`], [`EditableDetailObjectTool`] and [`EditableWallmarkTool`]
/// read.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EditableBinaryPart {
  pub guid: EditableLevelGuid,
  /// `ObjClassID` of the tool.
  pub class_id: u32,
  /// Output of the tool's `SaveStream`, as stored.
  pub data: Vec<u8>,
  /// Stored order of the chunks, with the ones no field takes.
  pub layout: ChunkLayout,
}

impl EditableBinaryPart {
  /// Id of the GUID chunk, `CHUNK_TOOLS_GUID`.
  pub const GUID_CHUNK_ID: u32 = 0x7000;

  /// Id of the data chunk before the tool's class id is added, `CHUNK_TOOLS_DATA`.
  pub const DATA_CHUNK_ID: u32 = 0x8000;

  /// Size of the GUID chunk in bytes.
  pub const GUID_SIZE: u64 = 16;

  /// Returns the class id of a tool that saves chunks, by its name, or `None` for a tool that saves text.
  pub fn get_tool_class_id(tool: &str) -> Option<u32> {
    match tool {
      EditableAiMapTool::TOOL_NAME => Some(EditableAiMapTool::CLASS_ID),
      EditableDetailObjectTool::TOOL_NAME => Some(EditableDetailObjectTool::CLASS_ID),
      EditableWallmarkTool::TOOL_NAME => Some(EditableWallmarkTool::CLASS_ID),
      _ => None,
    }
  }

  /// Reads a binary part as `EScene::LoadLevelPart` does, taking the stream from the data chunk of `class_id`.
  ///
  /// Without a class, or when no chunk has it, the first data chunk is the stream, and [`Self::class_id`] tells whose
  /// it is. Other data chunks stay in the layout.
  ///
  /// # Errors
  ///
  /// Returns an error when the bytes are not chunks, the GUID chunk is missing or not 16 bytes, or no data chunk is
  /// present, which the editor reports as a corrupted part.
  pub fn read_from_bytes(bytes: Vec<u8>, class_id: Option<u32>) -> XrfResult<Self> {
    let wanted: Option<u32> = class_id.and_then(|class_id| Self::DATA_CHUNK_ID.checked_add(class_id));
    let mut reader: ChunkReader<InMemoryChunkDataSource> = ChunkReader::from_vec(bytes)?;
    let is_wanted_held: bool = wanted.is_some_and(|wanted| {
      reader
        .list_children()
        .is_ok_and(|chunks| chunks.iter().any(|chunk| chunk.id == wanted))
    });
    let mut guid: Option<EditableLevelGuid> = None;
    let mut found_class: Option<u32> = None;
    let mut data: Option<Vec<u8>> = None;
    let layout: ChunkLayout = ChunkLayout::read(&mut reader, |chunk| {
      match chunk.id {
        Self::GUID_CHUNK_ID if guid.is_none() => {
          if chunk.read_bytes_remain() != Self::GUID_SIZE {
            return Err(XrfError::invalid(format!(
              "Level part GUID chunk holds {} bytes, expected {}",
              chunk.read_bytes_remain(),
              Self::GUID_SIZE
            )));
          }

          guid = Some(EditableLevelGuid::read(chunk)?);
        }
        id if id >= Self::DATA_CHUNK_ID && data.is_none() && (!is_wanted_held || Some(id) == wanted) => {
          found_class = Some(id - Self::DATA_CHUNK_ID);
          data = Some(chunk.read_remaining()?);
        }
        _ => return Ok(false),
      }

      Ok(true)
    })?;
    let guid: EditableLevelGuid = guid.ok_or_else(|| XrfError::invalid("Level part has no GUID chunk"))?;
    let (Some(class_id), Some(data)) = (found_class, data) else {
      return Err(XrfError::invalid("Level part has no tool data chunk"));
    };

    Ok(Self {
      guid,
      class_id,
      data,
      layout,
    })
  }

  /// Writes the GUID chunk and the tool's data chunk, in the stored order.
  ///
  /// # Errors
  ///
  /// Returns an error when the class id would overflow the data chunk's id or the data is larger than a chunk holds.
  pub fn write_to_bytes(&self) -> XrfResult<Vec<u8>> {
    let data_chunk_id: u32 = Self::DATA_CHUNK_ID
      .checked_add(self.class_id)
      .ok_or_else(|| XrfError::invalid(format!("Level part class id {} overflows its chunk id", self.class_id)))?;
    let mut sequence: ChunkSequence = ChunkSequence::new();

    sequence.push(Self::GUID_CHUNK_ID, |writer| self.guid.write(writer))?;
    sequence.push(data_chunk_id, |writer| {
      Ok(std::io::Write::write_all(writer, &self.data)?)
    })?;

    let mut writer: ChunkWriter = ChunkWriter::new();

    self.layout.write(&mut writer, sequence)?;

    Ok(writer.buffer)
  }
}
