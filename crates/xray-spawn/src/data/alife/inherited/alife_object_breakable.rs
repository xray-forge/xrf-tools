use serde::{Deserialize, Serialize};
use xray_chunk::{ChunkFieldReader, ChunkFieldWriter};
use xrf_error::{XrfError, XrfResult};
use xrf_ltx::{LtxRead, LtxSectionRead, LtxSectionWrite, LtxWrite};

use crate::data::alife::inherited::alife_object_dynamic_visual::AlifeObjectDynamicVisual;
use crate::data::alife::packet::alife_packets_read_write::AlifePacketsReadWrite;
use crate::data::alife::packet::spawn_layout::SpawnLayout;

#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AlifeObjectBreakable {
  pub base: AlifeObjectDynamicVisual,
  pub health: f32,
}

impl AlifePacketsReadWrite for AlifeObjectBreakable {
  /// Reads the breakable object from the chunk.
  fn read<S: ChunkFieldReader, U: ChunkFieldReader>(
    spawn: &mut S,
    update: &mut U,
    layout: SpawnLayout,
  ) -> XrfResult<Self> {
    Ok(Self {
      base: AlifeObjectDynamicVisual::read(spawn, update, layout)?,
      health: spawn.read_f32()?,
    })
  }

  /// Writes the breakable object into the chunk.
  fn write<S: ChunkFieldWriter, U: ChunkFieldWriter>(
    &self,
    spawn: &mut S,
    update: &mut U,
    layout: SpawnLayout,
  ) -> XrfResult {
    self.base.write(spawn, update, layout)?;
    spawn.write_f32(self.health)?;

    Ok(())
  }

  /// Imports the breakable object from its LTX section.
  fn import<L: LtxRead>(section_name: &str, ltx: &L, layout: SpawnLayout) -> XrfResult<Self> {
    let section: &L::Section = ltx.section(section_name).ok_or_else(|| {
      XrfError::invalid(format!(
        "ALife object '{}' should be defined in ltx file ({})",
        section_name,
        file!()
      ))
    })?;

    Ok(Self {
      base: AlifeObjectDynamicVisual::import(section_name, ltx, layout)?,
      health: section.read_field("breakable.health")?,
    })
  }

  /// Exports the object into its LTX section.
  fn export(&self, section_name: &str, ltx: &mut impl LtxWrite, layout: SpawnLayout) -> XrfResult {
    self.base.export(section_name, ltx, layout)?;

    ltx.with_section(section_name).set("breakable.health", self.health);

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
  use crate::data::alife::inherited::alife_object_breakable::AlifeObjectBreakable;
  use crate::data::alife::inherited::alife_object_dynamic_visual::AlifeObjectDynamicVisual;
  use crate::data::alife::packet::alife_packets_read_write::AlifePacketsReadWrite;
  use crate::data::alife::packet::spawn_layout::SpawnLayout;
  use crate::data::graph::game_vertex_id::GameVertexId;

  #[test]
  fn test_read_write() -> XrfResult {
    let original: AlifeObjectBreakable = AlifeObjectBreakable {
      base: AlifeObjectDynamicVisual {
        base: AlifeObjectAbstract {
          game_vertex_id: GameVertexId(3200),
          distance: 50.0,
          direct_control: 6219,
          level_vertex_id: 239805,
          flags: 562,
          custom_data: String::from("custom-data"),
          story_id: 92378,
          spawn_story_id: 235067,
        },
        visual_name: String::from("visual-name"),
        visual_flags: 237,
      },
      health: 1.0,
    };

    assert_eq!(original.read_back(SpawnLayout::CALL_OF_PRIPYAT)?, (55, 0, original));

    Ok(())
  }

  #[test]
  fn test_import_export() -> XrfResult {
    let ltx_filename: String = GeneratedResources::sample_name(file!(), "import_export.ltx");
    let mut ltx: Ltx = Ltx::new();

    let original: AlifeObjectBreakable = AlifeObjectBreakable {
      base: AlifeObjectDynamicVisual {
        base: AlifeObjectAbstract {
          game_vertex_id: GameVertexId(1),
          distance: 25.0,
          direct_control: 6321,
          level_vertex_id: 246567,
          flags: 67,
          custom_data: String::from("custom-data"),
          story_id: 154,
          spawn_story_id: 364,
        },
        visual_name: String::from("visual-name"),
        visual_flags: 12,
      },
      health: 0.5,
    };

    original.export("data", &mut ltx, SpawnLayout::CALL_OF_PRIPYAT)?;

    ltx.write_to(&mut GeneratedResources::overwrite(&ltx_filename)?)?;

    let source: Ltx = Ltx::read_from_path(GeneratedResources::path(&ltx_filename))?;

    assert_eq!(
      AlifeObjectBreakable::import("data", &source, SpawnLayout::CALL_OF_PRIPYAT)?,
      original
    );

    Ok(())
  }

  #[test]
  fn test_serialize_deserialize() -> XrfResult {
    let original: AlifeObjectBreakable = AlifeObjectBreakable {
      base: AlifeObjectDynamicVisual {
        base: AlifeObjectAbstract {
          game_vertex_id: GameVertexId(5),
          distance: 3.0,
          direct_control: 265,
          level_vertex_id: 37465,
          flags: 354,
          custom_data: String::from("custom-data"),
          story_id: 3645,
          spawn_story_id: 36445,
        },
        visual_name: String::from("visual-name"),
        visual_flags: 34,
      },
      health: 0.63,
    };

    let mut file: File =
      GeneratedResources::overwrite(&GeneratedResources::sample_name(file!(), "serialize_deserialize.json"))?;

    file.write_all(to_string_pretty(&original).map_serialization_err()?.as_bytes())?;
    file.seek(SeekFrom::Start(0))?;

    let serialized: String = read_to_string(&mut file)?;

    assert_eq!(serialized.to_string(), serialized);

    assert_eq!(
      serde_json::from_str::<AlifeObjectBreakable>(&serialized).map_serialization_err()?,
      original
    );

    Ok(())
  }
}
