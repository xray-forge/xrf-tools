use serde::{Deserialize, Serialize};
use xray_chunk::{ChunkFieldReader, ChunkFieldWriter};
use xrf_error::{XrfError, XrfResult};
use xrf_ltx::{LtxRead, LtxSectionRead, LtxSectionWrite, LtxWrite};

#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AlifeGraphPoint {
  pub connection_point_name: String,
  pub connection_level_name: String,
  // todo: Use U32Bytes?
  // todo: Use U32Bytes?
  // todo: Use U32Bytes?
  pub location0: u8,
  pub location1: u8,
  pub location2: u8,
  pub location3: u8,
}
use crate::data::alife::packet::alife_packets_read_write::AlifePacketsReadWrite;
use crate::data::alife::packet::spawn_layout::SpawnLayout;

impl AlifePacketsReadWrite for AlifeGraphPoint {
  /// Reads the graph point from the chunk.
  fn read<S: ChunkFieldReader, U: ChunkFieldReader>(spawn: &mut S, _: &mut U, _: SpawnLayout) -> XrfResult<Self> {
    Ok(Self {
      connection_point_name: spawn.read_w1251_string()?,
      connection_level_name: spawn.read_w1251_string()?,
      location0: spawn.read_u8()?,
      location1: spawn.read_u8()?,
      location2: spawn.read_u8()?,
      location3: spawn.read_u8()?,
    })
  }

  /// Writes the graph point into the chunk.
  fn write<S: ChunkFieldWriter, U: ChunkFieldWriter>(&self, spawn: &mut S, _: &mut U, _: SpawnLayout) -> XrfResult {
    spawn.write_w1251_string(&self.connection_point_name)?;
    spawn.write_w1251_string(&self.connection_level_name)?;
    spawn.write_u8(self.location0)?;
    spawn.write_u8(self.location1)?;
    spawn.write_u8(self.location2)?;
    spawn.write_u8(self.location3)?;

    Ok(())
  }

  /// Imports the graph from its LTX section.
  fn import<L: LtxRead>(section_name: &str, ltx: &L, _: SpawnLayout) -> XrfResult<Self> {
    let section: &L::Section = ltx.section(section_name).ok_or_else(|| {
      XrfError::invalid(format!(
        "ALife object '{}' should be defined in ltx file ({})",
        section_name,
        file!()
      ))
    })?;

    Ok(Self {
      connection_point_name: section.read_field("graph_point.connection_point_name")?,
      connection_level_name: section.read_field("graph_point.connection_level_name")?,
      location0: section.read_field("graph_point.location0")?,
      location1: section.read_field("graph_point.location1")?,
      location2: section.read_field("graph_point.location2")?,
      location3: section.read_field("graph_point.location3")?,
    })
  }

  /// Exports the object into its LTX section.
  fn export(&self, section_name: &str, ltx: &mut impl LtxWrite, _: SpawnLayout) -> XrfResult {
    ltx
      .with_section(section_name)
      .set("graph_point.connection_point_name", &self.connection_point_name)
      .set("graph_point.connection_level_name", &self.connection_level_name)
      .set("graph_point.location0", self.location0)
      .set("graph_point.location1", self.location1)
      .set("graph_point.location2", self.location2)
      .set("graph_point.location3", self.location3);

    Ok(())
  }
}

#[cfg(test)]
mod tests {
  use std::io::{Seek, SeekFrom, Write, read_to_string};

  use serde_json::to_string_pretty;
  use xrf_error::{MapXrfErr, XrfResult};
  use xrf_fs::File;
  use xrf_ltx::Ltx;
  use xrf_testing::GeneratedResources;

  use crate::data::alife::inherited::alife_graph_point::AlifeGraphPoint;
  use crate::data::alife::packet::alife_packets_read_write::AlifePacketsReadWrite;
  use crate::data::alife::packet::spawn_layout::SpawnLayout;

  #[test]
  fn test_read_write() -> XrfResult {
    let original: AlifeGraphPoint = AlifeGraphPoint {
      connection_point_name: String::from("point-name"),
      connection_level_name: String::from("level-name"),
      location0: 0,
      location1: 1,
      location2: 2,
      location3: 3,
    };

    assert_eq!(original.read_back(SpawnLayout::CALL_OF_PRIPYAT)?, (26, 0, original));

    Ok(())
  }

  #[test]
  fn test_import_export() -> XrfResult {
    let ltx_filename: String = GeneratedResources::sample_name(file!(), "import_export.ltx");
    let mut ltx: Ltx = Ltx::new();

    let original: AlifeGraphPoint = AlifeGraphPoint {
      connection_point_name: String::from("point-name"),
      connection_level_name: String::from("level-name"),
      location0: 0,
      location1: 10,
      location2: 20,
      location3: 30,
    };

    original.export("data", &mut ltx, SpawnLayout::CALL_OF_PRIPYAT)?;

    ltx.write_to(&mut GeneratedResources::overwrite(&ltx_filename)?)?;

    let source: Ltx = Ltx::read_from_path(GeneratedResources::path(&ltx_filename))?;

    assert_eq!(
      AlifeGraphPoint::import("data", &source, SpawnLayout::CALL_OF_PRIPYAT)?,
      original
    );

    Ok(())
  }

  #[test]
  fn test_serialize_deserialize() -> XrfResult {
    let original: AlifeGraphPoint = AlifeGraphPoint {
      connection_point_name: String::from("point-name"),
      connection_level_name: String::from("level-name"),
      location0: 0,
      location1: 100,
      location2: 200,
      location3: 255,
    };

    let mut file: File =
      GeneratedResources::overwrite(&GeneratedResources::sample_name(file!(), "serialize_deserialize.json"))?;

    file.write_all(to_string_pretty(&original).map_serialization_err()?.as_bytes())?;
    file.seek(SeekFrom::Start(0))?;

    let serialized: String = read_to_string(&mut file)?;

    assert_eq!(serialized.to_string(), serialized);

    assert_eq!(
      serde_json::from_str::<AlifeGraphPoint>(&serialized).map_serialization_err()?,
      original
    );

    Ok(())
  }
}
