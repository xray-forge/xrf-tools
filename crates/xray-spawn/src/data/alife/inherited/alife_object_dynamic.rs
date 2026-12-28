use serde::{Deserialize, Serialize};
use xray_chunk::{ChunkFieldReader, ChunkFieldWriter};
use xrf_error::XrfResult;
use xrf_ltx::{LtxImportExport, LtxRead, LtxWrite};

use crate::data::alife::inherited::alife_object_abstract::AlifeObjectAbstract;
use crate::data::alife::packet::alife_packets_read_write::AlifePacketsReadWrite;
use crate::data::alife::packet::spawn_layout::SpawnLayout;

#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AlifeObjectDynamic {
  pub base: AlifeObjectAbstract,
}

impl AlifePacketsReadWrite for AlifeObjectDynamic {
  /// Reads the dynamic object from the chunk.
  fn read<S: ChunkFieldReader, U: ChunkFieldReader>(spawn: &mut S, _: &mut U, _: SpawnLayout) -> XrfResult<Self> {
    Ok(Self { base: spawn.read_xr()? })
  }

  /// Writes the dynamic object into the chunk.
  fn write<S: ChunkFieldWriter, U: ChunkFieldWriter>(&self, spawn: &mut S, _: &mut U, _: SpawnLayout) -> XrfResult {
    spawn.write_xr(&self.base)?;

    Ok(())
  }

  /// Imports the dynamic object from its LTX section.
  fn import<L: LtxRead>(section_name: &str, ltx: &L, _: SpawnLayout) -> XrfResult<Self> {
    Ok(Self {
      base: AlifeObjectAbstract::import(section_name, ltx)?,
    })
  }

  /// Exports the object into its LTX section.
  fn export(&self, section_name: &str, ltx: &mut impl LtxWrite, _: SpawnLayout) -> XrfResult {
    self.base.export(section_name, ltx)?;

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
  use crate::data::alife::inherited::alife_object_dynamic::AlifeObjectDynamic;
  use crate::data::alife::packet::alife_packets_read_write::AlifePacketsReadWrite;
  use crate::data::alife::packet::spawn_layout::SpawnLayout;
  use crate::data::graph::game_vertex_id::GameVertexId;

  #[test]
  fn test_read_write() -> XrfResult {
    let original: AlifeObjectDynamic = AlifeObjectDynamic {
      base: AlifeObjectAbstract {
        game_vertex_id: GameVertexId(1001),
        distance: 65.25,
        direct_control: 412421,
        level_vertex_id: 66231,
        flags: 33,
        custom_data: String::from("custom_data"),
        story_id: 400,
        spawn_story_id: 32,
      },
    };

    assert_eq!(original.read_back(SpawnLayout::CALL_OF_PRIPYAT)?, (38, 0, original));

    Ok(())
  }

  #[test]
  fn test_import_export() -> XrfResult {
    let ltx_filename: String = GeneratedResources::sample_name(file!(), "import_export.ltx");
    let mut ltx: Ltx = Ltx::new();

    let original: AlifeObjectDynamic = AlifeObjectDynamic {
      base: AlifeObjectAbstract {
        game_vertex_id: GameVertexId(5),
        distance: 5.25,
        direct_control: 52,
        level_vertex_id: 636,
        flags: 25,
        custom_data: String::from("custom_data"),
        story_id: 26,
        spawn_story_id: 36,
      },
    };

    original.export("data", &mut ltx, SpawnLayout::CALL_OF_PRIPYAT)?;

    ltx.write_to(&mut GeneratedResources::overwrite(&ltx_filename)?)?;

    let source: Ltx = Ltx::read_from_path(GeneratedResources::path(&ltx_filename))?;

    assert_eq!(
      AlifeObjectDynamic::import("data", &source, SpawnLayout::CALL_OF_PRIPYAT)?,
      original
    );

    Ok(())
  }

  #[test]
  fn test_serialize_deserialize() -> XrfResult {
    let original: AlifeObjectDynamic = AlifeObjectDynamic {
      base: AlifeObjectAbstract {
        game_vertex_id: GameVertexId(73),
        distance: 1.25,
        direct_control: 73435,
        level_vertex_id: 3456,
        flags: 3,
        custom_data: String::from("custom_data"),
        story_id: 54,
        spawn_story_id: 64,
      },
    };

    let mut file: File =
      GeneratedResources::overwrite(&GeneratedResources::sample_name(file!(), "serialize_deserialize.json"))?;

    file.write_all(to_string_pretty(&original).map_serialization_err()?.as_bytes())?;
    file.seek(SeekFrom::Start(0))?;

    let serialized: String = read_to_string(&mut file)?;

    assert_eq!(serialized.to_string(), serialized);

    assert_eq!(
      serde_json::from_str::<AlifeObjectDynamic>(&serialized).map_serialization_err()?,
      original
    );

    Ok(())
  }
}
