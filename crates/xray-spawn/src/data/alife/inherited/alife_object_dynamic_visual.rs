use serde::{Deserialize, Serialize};
use xray_chunk::{ChunkFieldReader, ChunkFieldWriter};
use xrf_error::{XrfError, XrfResult};
use xrf_ltx::{LtxImportExport, LtxRead, LtxSectionRead, LtxSectionWrite, LtxWrite};

use crate::data::alife::inherited::alife_object_abstract::AlifeObjectAbstract;
use crate::data::alife::packet::alife_packets_read_write::AlifePacketsReadWrite;
use crate::data::alife::packet::spawn_layout::SpawnLayout;

#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AlifeObjectDynamicVisual {
  pub base: AlifeObjectAbstract,
  pub visual_name: String,
  pub visual_flags: u8,
}

impl AlifePacketsReadWrite for AlifeObjectDynamicVisual {
  /// Reads the visual object from the chunk.
  fn read<S: ChunkFieldReader, U: ChunkFieldReader>(spawn: &mut S, _: &mut U, _: SpawnLayout) -> XrfResult<Self> {
    Ok(Self {
      base: spawn.read_xr()?,
      visual_name: spawn.read_w1251_string()?,
      visual_flags: spawn.read_u8()?,
    })
  }

  /// Writes the visual object into the chunk.
  fn write<S: ChunkFieldWriter, U: ChunkFieldWriter>(&self, spawn: &mut S, _: &mut U, _: SpawnLayout) -> XrfResult {
    spawn.write_xr(&self.base)?;
    spawn.write_w1251_string(&self.visual_name)?;
    spawn.write_u8(self.visual_flags)?;

    Ok(())
  }

  /// Imports the visual object from its LTX section.
  fn import<L: LtxRead>(section_name: &str, ltx: &L, _: SpawnLayout) -> XrfResult<Self> {
    let section: &L::Section = ltx.section(section_name).ok_or_else(|| {
      XrfError::invalid(format!(
        "ALife object '{}' should be defined in ltx file ({})",
        section_name,
        file!()
      ))
    })?;

    Ok(Self {
      base: AlifeObjectAbstract::import(section_name, ltx)?,
      visual_name: section.read_field("dynamic_visual.visual_name")?,
      visual_flags: section.read_field("dynamic_visual.visual_flags")?,
    })
  }

  /// Exports the object into its LTX section.
  fn export(&self, section_name: &str, ltx: &mut impl LtxWrite, _: SpawnLayout) -> XrfResult {
    self.base.export(section_name, ltx)?;

    ltx
      .with_section(section_name)
      .set("dynamic_visual.visual_name", &self.visual_name)
      .set("dynamic_visual.visual_flags", self.visual_flags);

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

  use crate::data::alife::inherited::alife_object_abstract::AlifeObjectAbstract;
  use crate::data::alife::inherited::alife_object_dynamic_visual::AlifeObjectDynamicVisual;
  use crate::data::alife::packet::alife_packets_read_write::AlifePacketsReadWrite;
  use crate::data::alife::packet::spawn_layout::SpawnLayout;
  use crate::data::graph::game_vertex_id::GameVertexId;

  #[test]
  fn test_read_write() -> XrfResult {
    let original: AlifeObjectDynamicVisual = AlifeObjectDynamicVisual {
      base: AlifeObjectAbstract {
        game_vertex_id: GameVertexId(1001),
        distance: 65.25,
        direct_control: 412421,
        level_vertex_id: 66231,
        flags: 33,
        custom_data: String::from("custom_data"),
        story_id: 400,
        spawn_story_id: 25,
      },
      visual_name: String::from("visual-name"),
      visual_flags: 33,
    };

    assert_eq!(original.read_back(SpawnLayout::CALL_OF_PRIPYAT)?, (51, 0, original));

    Ok(())
  }

  #[test]
  fn test_import_export() -> XrfResult {
    let ltx_filename: String = GeneratedResources::sample_name(file!(), "import_export.ltx");
    let mut ltx: Ltx = Ltx::new();

    let first: AlifeObjectDynamicVisual = AlifeObjectDynamicVisual {
      base: AlifeObjectAbstract {
        game_vertex_id: GameVertexId(41243),
        distance: 24.5,
        direct_control: 523,
        level_vertex_id: 7243,
        flags: 23,
        custom_data: String::from("custom_data_first"),
        story_id: 253,
        spawn_story_id: 6262,
      },
      visual_name: String::from("visual-name-first"),
      visual_flags: 34,
    };

    let second: AlifeObjectDynamicVisual = AlifeObjectDynamicVisual {
      base: AlifeObjectAbstract {
        game_vertex_id: GameVertexId(325),
        distance: 12.65,
        direct_control: 143,
        level_vertex_id: 36421,
        flags: 342,
        custom_data: String::from("second"),
        story_id: 235,
        spawn_story_id: 45672,
      },
      visual_name: String::from("visual-name-second"),
      visual_flags: 54,
    };

    first.export("first", &mut ltx, SpawnLayout::CALL_OF_PRIPYAT)?;
    second.export("second", &mut ltx, SpawnLayout::CALL_OF_PRIPYAT)?;

    ltx.write_to(&mut GeneratedResources::overwrite(&ltx_filename)?)?;

    let source: Ltx = Ltx::read_from_path(GeneratedResources::path(&ltx_filename))?;

    assert_eq!(
      AlifeObjectDynamicVisual::import("first", &source, SpawnLayout::CALL_OF_PRIPYAT)?,
      first
    );
    assert_eq!(
      AlifeObjectDynamicVisual::import("second", &source, SpawnLayout::CALL_OF_PRIPYAT)?,
      second
    );

    Ok(())
  }

  #[test]
  fn test_serialize_deserialize() -> XrfResult {
    let original: AlifeObjectDynamicVisual = AlifeObjectDynamicVisual {
      base: AlifeObjectAbstract {
        game_vertex_id: GameVertexId(325),
        distance: 523.100,
        direct_control: 25313,
        level_vertex_id: 235,
        flags: 342,
        custom_data: String::from("custom_data_serde"),
        story_id: 235,
        spawn_story_id: 45672,
      },
      visual_name: String::from("visual-name-serde"),
      visual_flags: 33,
    };

    let mut file: File =
      GeneratedResources::overwrite(&GeneratedResources::sample_name(file!(), "serialize_deserialize.json"))?;

    file.write_all(to_string_pretty(&original).map_serialization_err()?.as_bytes())?;
    file.seek(SeekFrom::Start(0))?;

    let serialized: String = read_to_string(&mut file)?;

    assert_eq!(serialized.to_string(), serialized);
    assert_eq!(
      original,
      serde_json::from_str::<AlifeObjectDynamicVisual>(&serialized).map_serialization_err()?
    );

    Ok(())
  }
}
