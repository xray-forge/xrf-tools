use serde::{Deserialize, Serialize};
use xray_chunk::{ChunkFieldReadWrite, ChunkFieldReader, ChunkFieldWriter};
use xrf_error::{XrfError, XrfResult};
use xrf_ltx::{LtxImportExport, LtxRead, LtxSectionRead, LtxSectionWrite, LtxWrite};
use xrf_text::UrlBase64;

use crate::data::graph::game_vertex_id::GameVertexId;

/// Fields every ALife object shares (`CSE_ALifeObject`).
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AlifeObjectAbstract {
  pub game_vertex_id: GameVertexId,
  pub distance: f32,
  pub direct_control: u32,
  pub level_vertex_id: u32,
  pub flags: u32,
  pub custom_data: String,
  pub story_id: u32,
  pub spawn_story_id: u32,
}

impl AlifeObjectAbstract {
  /// Story id of an object without one (`INVALID_STORY_ID`, `xrServerEntities/alife_space.h`).
  pub const INVALID_STORY_ID: u32 = u32::MAX;

  /// Returns the object's game vertex, `None` for an object no spawn build has placed on the graph.
  pub fn get_game_vertex_id(&self) -> Option<GameVertexId> {
    (self.game_vertex_id != GameVertexId::NONE).then_some(self.game_vertex_id)
  }

  /// Returns the object's story id, `None` for an object without one.
  pub fn get_story_id(&self) -> Option<u32> {
    (self.story_id != Self::INVALID_STORY_ID).then_some(self.story_id)
  }
}

/// Field order of `CSE_ALifeObject::STATE_Write`.
impl ChunkFieldReadWrite for AlifeObjectAbstract {
  fn read_fields<R: ChunkFieldReader>(reader: &mut R) -> XrfResult<Self> {
    Ok(Self {
      game_vertex_id: GameVertexId::of_stored(reader.read_u16()?),
      distance: reader.read_f32()?,
      direct_control: reader.read_u32()?,
      level_vertex_id: reader.read_u32()?,
      flags: reader.read_u32()?,
      custom_data: reader.read_w1251_string()?,
      story_id: reader.read_u32()?,
      spawn_story_id: reader.read_u32()?,
    })
  }

  fn write_fields<W: ChunkFieldWriter>(&self, writer: &mut W) -> XrfResult {
    writer.write_u16(self.game_vertex_id.to_stored()?)?;
    writer.write_f32(self.distance)?;
    writer.write_u32(self.direct_control)?;
    writer.write_u32(self.level_vertex_id)?;
    writer.write_u32(self.flags)?;
    writer.write_w1251_string(&self.custom_data)?;
    writer.write_u32(self.story_id)?;
    writer.write_u32(self.spawn_story_id)
  }
}

impl LtxImportExport for AlifeObjectAbstract {
  /// Imports the ALife object from its LTX section.
  fn import<L: LtxRead>(section_name: &str, ltx: &L) -> XrfResult<Self> {
    let section: &L::Section = ltx.section(section_name).ok_or_else(|| {
      XrfError::invalid(format!(
        "ALife object '{}' should be defined in ltx file ({})",
        section_name,
        file!()
      ))
    })?;

    Ok(Self {
      game_vertex_id: GameVertexId::of_stored(section.read_field("abstract.game_vertex_id")?),
      distance: section.read_field("abstract.distance")?,
      direct_control: section.read_field("abstract.direct_control")?,
      level_vertex_id: section.read_field("abstract.level_vertex_id")?,
      flags: section.read_field("abstract.flags")?,
      custom_data: UrlBase64::decode_text(&section.read_field::<String>("abstract.custom_data")?)?,
      story_id: section.read_field("abstract.story_id")?,
      spawn_story_id: section.read_field("abstract.spawn_story_id")?,
    })
  }

  /// Exports the object into its LTX section.
  fn export(&self, section_name: &str, ltx: &mut impl LtxWrite) -> XrfResult {
    ltx
      .with_section(section_name)
      .set("abstract.game_vertex_id", self.game_vertex_id.to_stored()?)
      .set("abstract.distance", self.distance)
      .set("abstract.direct_control", self.direct_control)
      .set("abstract.level_vertex_id", self.level_vertex_id)
      .set("abstract.flags", self.flags)
      .set("abstract.custom_data", UrlBase64::encode(&self.custom_data))
      .set("abstract.story_id", self.story_id)
      .set("abstract.spawn_story_id", self.spawn_story_id);

    Ok(())
  }
}

#[cfg(test)]
mod tests {
  use std::io::{Seek, SeekFrom, Write, read_to_string};

  use serde_json::to_string_pretty;
  use xray_chunk::{ChunkReadWrite, ChunkReader, ChunkWriter};
  use xrf_error::{MapXrfErr, XrfError, XrfResult};
  use xrf_fs::File;
  use xrf_ltx::{Ltx, LtxImportExport, LtxSectionWrite};
  use xrf_testing::{FileSlice, GeneratedResources};

  use crate::data::alife::inherited::alife_object_abstract::AlifeObjectAbstract;
  use crate::data::graph::game_vertex_id::GameVertexId;

  #[test]
  fn test_read_write() -> XrfResult {
    let mut writer: ChunkWriter = ChunkWriter::new();
    let filename: String = GeneratedResources::sample_name(file!(), "read_write.chunk");

    let original: AlifeObjectAbstract = AlifeObjectAbstract {
      game_vertex_id: GameVertexId(1001),
      distance: 65.25,
      direct_control: 412421,
      level_vertex_id: 66231,
      flags: 33,
      custom_data: String::from("custom_data"),
      story_id: 400,
      spawn_story_id: 25,
    };

    original.write(&mut writer)?;

    assert_eq!(writer.bytes_written(), 38);

    let bytes_written: usize = writer.flush_chunk_into(&mut GeneratedResources::overwrite(&filename)?, 0)?;

    assert_eq!(bytes_written, 38);

    let file: FileSlice = GeneratedResources::open_slice(&filename)?;

    assert_eq!(file.bytes_remaining(), 38 + 8);

    let mut reader: ChunkReader = ChunkReader::from_slice(file)?.read_child_by_index(0)?;

    assert_eq!(AlifeObjectAbstract::read(&mut reader)?, original);

    Ok(())
  }

  #[test]
  fn test_game_vertex_id() {
    let mut object: AlifeObjectAbstract = AlifeObjectAbstract {
      game_vertex_id: GameVertexId(0),
      distance: 0.0,
      direct_control: 0,
      level_vertex_id: 0,
      flags: 0,
      custom_data: String::new(),
      story_id: 0,
      spawn_story_id: 0,
    };

    assert_eq!(object.get_game_vertex_id(), Some(GameVertexId(0)));

    object.game_vertex_id = GameVertexId::NONE;

    assert_eq!(object.get_game_vertex_id(), None);
  }

  #[test]
  fn test_story_id() {
    let mut object: AlifeObjectAbstract = AlifeObjectAbstract {
      game_vertex_id: GameVertexId(0),
      distance: 0.0,
      direct_control: 0,
      level_vertex_id: 0,
      flags: 0,
      custom_data: String::new(),
      story_id: 400,
      spawn_story_id: 0,
    };

    assert_eq!(object.get_story_id(), Some(400));

    object.story_id = AlifeObjectAbstract::INVALID_STORY_ID;

    assert_eq!(object.get_story_id(), None);
  }

  #[test]
  fn test_import_export() -> XrfResult {
    let ltx_filename: String = GeneratedResources::sample_name(file!(), "import_export.ltx");
    let mut ltx: Ltx = Ltx::new();

    let first: AlifeObjectAbstract = AlifeObjectAbstract {
      game_vertex_id: GameVertexId(1001),
      distance: 65.25,
      direct_control: 412421,
      level_vertex_id: 66231,
      flags: 33,
      custom_data: String::from("[custom_data_section] field1 = 1\r\n field2 = 2\r\n"),
      story_id: 400,
      spawn_story_id: 25,
    };

    let second: AlifeObjectAbstract = AlifeObjectAbstract {
      game_vertex_id: GameVertexId(1002),
      distance: 23.376,
      direct_control: 421,
      level_vertex_id: 75486,
      flags: 6,
      custom_data: String::new(),
      story_id: 2345,
      spawn_story_id: 255,
    };

    first.export("first", &mut ltx)?;
    second.export("second", &mut ltx)?;

    ltx.write_to(&mut GeneratedResources::overwrite(&ltx_filename)?)?;

    let source: Ltx = Ltx::read_from_path(GeneratedResources::path(&ltx_filename))?;

    assert_eq!(AlifeObjectAbstract::import("first", &source)?, first);
    assert_eq!(AlifeObjectAbstract::import("second", &source)?, second);

    Ok(())
  }

  #[test]
  fn test_import_rejects_non_utf8_custom_data() -> XrfResult {
    let original: AlifeObjectAbstract = AlifeObjectAbstract {
      game_vertex_id: GameVertexId(1001),
      distance: 65.25,
      direct_control: 412421,
      level_vertex_id: 66231,
      flags: 33,
      custom_data: String::from("custom_data"),
      story_id: 400,
      spawn_story_id: 25,
    };
    let mut ltx: Ltx = Ltx::new();

    original.export("object", &mut ltx)?;
    ltx.with_section("object").set("abstract.custom_data", "_w");

    assert!(matches!(
      AlifeObjectAbstract::import("object", &ltx),
      Err(XrfError::Invalid { message }) if message.contains("not valid UTF-8")
    ));

    Ok(())
  }

  #[test]
  fn test_serialize_deserialize() -> XrfResult {
    let original: AlifeObjectAbstract = AlifeObjectAbstract {
      game_vertex_id: GameVertexId(1005),
      distance: 23.25,
      direct_control: 262342,
      level_vertex_id: 25341,
      flags: 34,
      custom_data: String::from("[custom_data_section] field1 = 1\r\n field2 = 2\r\n"),
      story_id: 433,
      spawn_story_id: 36,
    };

    let mut file: File =
      GeneratedResources::overwrite(&GeneratedResources::sample_name(file!(), "serialize_deserialize.json"))?;

    file.write_all(to_string_pretty(&original).map_serialization_err()?.as_bytes())?;
    file.seek(SeekFrom::Start(0))?;

    let serialized: String = read_to_string(&mut file)?;

    assert_eq!(serialized.to_string(), serialized);
    assert_eq!(
      original,
      serde_json::from_str::<AlifeObjectAbstract>(&serialized).map_serialization_err()?
    );

    Ok(())
  }
}
