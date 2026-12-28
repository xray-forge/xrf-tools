use serde::{Deserialize, Serialize};
use xray_chunk::{ChunkFieldReader, ChunkFieldWriter};
use xrf_error::{XrfError, XrfResult};
use xrf_ltx::{LtxImportExport, LtxRead, LtxSectionRead, LtxSectionWrite, LtxWrite};

use crate::data::alife::inherited::alife_object_dynamic_visual::AlifeObjectDynamicVisual;
use crate::data::alife::inherited::alife_object_skeleton::AlifeObjectSkeleton;
use crate::data::alife::packet::alife_packets_read_write::AlifePacketsReadWrite;
use crate::data::alife::packet::spawn_layout::SpawnLayout;

#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AlifeObjectCar {
  pub base: AlifeObjectDynamicVisual,
  pub skeleton: AlifeObjectSkeleton,
  pub health: f32,
}

impl AlifePacketsReadWrite for AlifeObjectCar {
  /// Reads the car from the chunk.
  fn read<S: ChunkFieldReader, U: ChunkFieldReader>(
    spawn: &mut S,
    update: &mut U,
    layout: SpawnLayout,
  ) -> XrfResult<Self> {
    Ok(Self {
      base: AlifeObjectDynamicVisual::read(spawn, update, layout)?,
      skeleton: spawn.read_xr()?,
      health: spawn.read_f32()?,
    })
  }

  /// Writes the car into the chunk.
  fn write<S: ChunkFieldWriter, U: ChunkFieldWriter>(
    &self,
    spawn: &mut S,
    update: &mut U,
    layout: SpawnLayout,
  ) -> XrfResult {
    self.base.write(spawn, update, layout)?;
    spawn.write_xr(&self.skeleton)?;
    spawn.write_f32(self.health)?;

    Ok(())
  }

  /// Imports the car from its LTX section.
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
      skeleton: AlifeObjectSkeleton::import(section_name, ltx)?,
      health: section.read_field("car.health")?,
    })
  }

  /// Exports the object into its LTX section.
  fn export(&self, section_name: &str, ltx: &mut impl LtxWrite, layout: SpawnLayout) -> XrfResult {
    self.base.export(section_name, ltx, layout)?;
    self.skeleton.export(section_name, ltx)?;

    ltx.with_section(section_name).set("car.health", self.health);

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
  use crate::data::alife::inherited::alife_object_car::AlifeObjectCar;
  use crate::data::alife::inherited::alife_object_dynamic_visual::AlifeObjectDynamicVisual;
  use crate::data::alife::inherited::alife_object_skeleton::AlifeObjectSkeleton;
  use crate::data::alife::packet::alife_packets_read_write::AlifePacketsReadWrite;
  use crate::data::alife::packet::spawn_layout::SpawnLayout;
  use crate::data::graph::game_vertex_id::GameVertexId;

  // Matches version 128 cars found in mod spawns.
  fn new_mock(health: f32) -> AlifeObjectCar {
    AlifeObjectCar {
      base: AlifeObjectDynamicVisual {
        base: AlifeObjectAbstract {
          game_vertex_id: GameVertexId(6432),
          distance: 243.53,
          direct_control: 25364,
          level_vertex_id: 3541,
          flags: 43,
          custom_data: String::from("custom-data"),
          story_id: 64353,
          spawn_story_id: 2533,
        },
        visual_name: String::from("dynamics\\vehicles\\btr\\veh_btr_script_u_01"),
        visual_flags: 0,
      },
      skeleton: AlifeObjectSkeleton {
        name: String::from("$editor"),
        flags: 0,
        source_id: 65535,
      },
      health,
    }
  }

  #[test]
  fn test_read_write() -> XrfResult {
    let original: AlifeObjectCar = new_mock(1.0);

    assert_eq!(original.read_back(SpawnLayout::CALL_OF_PRIPYAT)?, (96, 0, original));

    Ok(())
  }

  // The engine divides health above one; the stored value is kept so that unpack and pack stay byte identical.
  #[test]
  fn test_read_write_preserves_health_above_one() -> XrfResult {
    let original: AlifeObjectCar = new_mock(85.0);
    let (_, _, read): (usize, usize, AlifeObjectCar) = original.read_back(SpawnLayout::CALL_OF_PRIPYAT)?;

    assert_eq!(read.health, 85.0);
    assert_eq!(read, original);

    Ok(())
  }

  #[test]
  fn test_import_export() -> XrfResult {
    let ltx_filename: String = GeneratedResources::sample_name(file!(), "import_export.ltx");
    let mut ltx: Ltx = Ltx::new();
    let original: AlifeObjectCar = new_mock(85.0);

    original.export("data", &mut ltx, SpawnLayout::CALL_OF_PRIPYAT)?;

    ltx.write_to(&mut GeneratedResources::overwrite(&ltx_filename)?)?;

    let source: Ltx = Ltx::read_from_path(GeneratedResources::path(&ltx_filename))?;

    assert_eq!(
      AlifeObjectCar::import("data", &source, SpawnLayout::CALL_OF_PRIPYAT)?,
      original
    );

    Ok(())
  }

  #[test]
  fn test_serialize_deserialize() -> XrfResult {
    let original: AlifeObjectCar = new_mock(1.0);

    let mut file: File =
      GeneratedResources::overwrite(&GeneratedResources::sample_name(file!(), "serialize_deserialize.json"))?;

    file.write_all(to_string_pretty(&original).map_serialization_err()?.as_bytes())?;
    file.seek(SeekFrom::Start(0))?;

    let serialized: String = read_to_string(&mut file)?;

    assert_eq!(
      serde_json::from_str::<AlifeObjectCar>(&serialized).map_serialization_err()?,
      original
    );

    Ok(())
  }
}
