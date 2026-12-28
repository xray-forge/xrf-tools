use serde::{Deserialize, Serialize};
use xray_chunk::{ChunkFieldReader, ChunkFieldWriter};
use xrf_error::{XrfError, XrfResult};
use xrf_ltx::{LtxRead, LtxSectionRead, LtxSectionWrite, LtxWrite};

use crate::data::alife::inherited::alife_object_anomaly_zone::AlifeObjectAnomalyZone;
use crate::data::alife::packet::alife_packets_read_write::AlifePacketsReadWrite;
use crate::data::alife::packet::spawn_layout::SpawnLayout;
use crate::data::generic::last_spawn_time::LastSpawnTime;

#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AlifeAnomalousZone {
  pub base: AlifeObjectAnomalyZone,
  pub last_spawn_time: LastSpawnTime,
}

impl AlifePacketsReadWrite for AlifeAnomalousZone {
  /// Reads the anomalous zone from the chunk.
  fn read<S: ChunkFieldReader, U: ChunkFieldReader>(
    spawn: &mut S,
    update: &mut U,
    layout: SpawnLayout,
  ) -> XrfResult<Self> {
    Ok(Self {
      base: AlifeObjectAnomalyZone::read(spawn, update, layout)?,
      last_spawn_time: spawn.read_xr()?,
    })
  }

  /// Writes the anomalous zone into the chunk.
  fn write<S: ChunkFieldWriter, U: ChunkFieldWriter>(
    &self,
    spawn: &mut S,
    update: &mut U,
    layout: SpawnLayout,
  ) -> XrfResult {
    self.base.write(spawn, update, layout)?;
    spawn.write_xr(&self.last_spawn_time)?;

    Ok(())
  }

  /// Imports the anomalous zone from its LTX section.
  fn import<L: LtxRead>(section_name: &str, ltx: &L, layout: SpawnLayout) -> XrfResult<Self> {
    let section: &L::Section = ltx.section(section_name).ok_or_else(|| {
      XrfError::invalid(format!(
        "ALife object '{}' should be defined in ltx file ({})",
        section_name,
        file!()
      ))
    })?;

    Ok(Self {
      base: AlifeObjectAnomalyZone::import(section_name, ltx, layout)?,
      last_spawn_time: LastSpawnTime::from_str_optional(
        section
          .read_optional_field::<String>("anomalous_zone.last_spawn_time")?
          .as_deref(),
      )?,
    })
  }

  /// Exports the object into its LTX section.
  fn export(&self, section_name: &str, ltx: &mut impl LtxWrite, layout: SpawnLayout) -> XrfResult {
    self.base.export(section_name, ltx, layout)?;

    ltx
      .with_section(section_name)
      .set("anomalous_zone.last_spawn_time", self.last_spawn_time.to_ltx_string());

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
  use xrf_math::{Affine3d, Sphere, Vector3d};
  use xrf_testing::GeneratedResources;

  use crate::data::alife::inherited::alife_anomalous_zone::AlifeAnomalousZone;
  use crate::data::alife::inherited::alife_object_abstract::AlifeObjectAbstract;
  use crate::data::alife::inherited::alife_object_anomaly_zone::AlifeObjectAnomalyZone;
  use crate::data::alife::inherited::alife_object_custom_zone::AlifeObjectCustomZone;
  use crate::data::alife::inherited::alife_object_space_restrictor::AlifeObjectSpaceRestrictor;
  use crate::data::alife::packet::alife_packets_read_write::AlifePacketsReadWrite;
  use crate::data::alife::packet::spawn_layout::SpawnLayout;
  use crate::data::generic::last_spawn_time::LastSpawnTime;
  use crate::data::generic::shape::Shape;
  use crate::data::generic::time::Time;
  use crate::data::graph::game_vertex_id::GameVertexId;

  #[test]
  fn test_read_write() -> XrfResult {
    let original: AlifeAnomalousZone = AlifeAnomalousZone {
      base: AlifeObjectAnomalyZone {
        base: AlifeObjectCustomZone {
          base: AlifeObjectSpaceRestrictor {
            base: AlifeObjectAbstract {
              game_vertex_id: GameVertexId(34565),
              distance: 234.0,
              direct_control: 2346,
              level_vertex_id: 7357,
              flags: 55,
              custom_data: String::from("custom-data"),
              story_id: 8567,
              spawn_story_id: 7685,
            },
            shape: vec![
              Shape::Sphere(Sphere {
                center: Vector3d::new(2.5, 5.1, 1.5),
                radius: 1.0,
              }),
              Shape::Box(Affine3d {
                x_axis: Vector3d::new(4.1, 1.1, 3.1),
                y_axis: Vector3d::new(1.1, 3.2, 3.3),
                z_axis: Vector3d::new(4.0, 5.0, 6.4),
                translation: Vector3d::new(9.2, 8.3, 3.0),
              }),
            ],
            restrictor_type: 4,
          },
          max_power: 1.0,
          owner_id: 64,
          enabled_time: 235,
          disabled_time: 3457,
          start_time_shift: 253,
        },
        offline_interactive_radius: 330.0,
        artefact_spawn_count: 4,
        artefact_position_offset: 12,
      },
      last_spawn_time: LastSpawnTime::Set(Time {
        year: 22,
        month: 10,
        day: 24,
        hour: 20,
        minute: 30,
        second: 50,
        millis: 250,
      }),
    };

    assert_eq!(original.read_back(SpawnLayout::CALL_OF_PRIPYAT)?, (145, 0, original));

    Ok(())
  }

  #[test]
  fn test_import_export() -> XrfResult {
    let ltx_filename: String = GeneratedResources::sample_name(file!(), "import_export.ltx");
    let mut ltx: Ltx = Ltx::new();

    let original: AlifeAnomalousZone = AlifeAnomalousZone {
      base: AlifeObjectAnomalyZone {
        base: AlifeObjectCustomZone {
          base: AlifeObjectSpaceRestrictor {
            base: AlifeObjectAbstract {
              game_vertex_id: GameVertexId(25),
              distance: 234.0,
              direct_control: 4,
              level_vertex_id: 7357,
              flags: 66,
              custom_data: String::from("custom-data"),
              story_id: 25,
              spawn_story_id: 7685,
            },
            shape: vec![
              Shape::Sphere(Sphere {
                center: Vector3d::new(2.5, 5.1, 1.5),
                radius: 1.0,
              }),
              Shape::Box(Affine3d {
                x_axis: Vector3d::new(6.1, 1.1, 3.1),
                y_axis: Vector3d::new(1.1, 3.2, 3.3),
                z_axis: Vector3d::new(4.0, 7.0, 6.4),
                translation: Vector3d::new(69.2, 28.3, 33.0),
              }),
            ],
            restrictor_type: 4,
          },
          max_power: 1.0,
          owner_id: 64,
          enabled_time: 235,
          disabled_time: 3457,
          start_time_shift: 253,
        },
        offline_interactive_radius: 330.0,
        artefact_spawn_count: 4,
        artefact_position_offset: 12,
      },
      last_spawn_time: LastSpawnTime::Set(Time {
        year: 22,
        month: 10,
        day: 25,
        hour: 20,
        minute: 30,
        second: 45,
        millis: 310,
      }),
    };

    original.export("data", &mut ltx, SpawnLayout::CALL_OF_PRIPYAT)?;

    ltx.write_to(&mut GeneratedResources::overwrite(&ltx_filename)?)?;

    let source: Ltx = Ltx::read_from_path(GeneratedResources::path(&ltx_filename))?;

    assert_eq!(
      AlifeAnomalousZone::import("data", &source, SpawnLayout::CALL_OF_PRIPYAT)?,
      original
    );

    Ok(())
  }

  #[test]
  fn test_serialize_deserialize() -> XrfResult {
    let original: AlifeAnomalousZone = AlifeAnomalousZone {
      base: AlifeObjectAnomalyZone {
        base: AlifeObjectCustomZone {
          base: AlifeObjectSpaceRestrictor {
            base: AlifeObjectAbstract {
              game_vertex_id: GameVertexId(3),
              distance: 25.0,
              direct_control: 2346,
              level_vertex_id: 7357,
              flags: 55,
              custom_data: String::from("custom-data"),
              story_id: 8567,
              spawn_story_id: 7685,
            },
            shape: vec![
              Shape::Sphere(Sphere {
                center: Vector3d::new(2.5, 5.1, 1.5),
                radius: 1.0,
              }),
              Shape::Box(Affine3d {
                x_axis: Vector3d::new(4.1, 1.1, 3.1),
                y_axis: Vector3d::new(2.1, 1.2, 2.3),
                z_axis: Vector3d::new(4.0, 5.0, 6.4),
                translation: Vector3d::new(3.2, 4.3, 5.0),
              }),
            ],
            restrictor_type: 4,
          },
          max_power: 1.0,
          owner_id: 25,
          enabled_time: 13,
          disabled_time: 12,
          start_time_shift: 15,
        },
        offline_interactive_radius: 330.0,
        artefact_spawn_count: 4,
        artefact_position_offset: 12,
      },
      last_spawn_time: LastSpawnTime::Set(Time {
        year: 22,
        month: 10,
        day: 24,
        hour: 20,
        minute: 30,
        second: 50,
        millis: 250,
      }),
    };

    let mut file: File =
      GeneratedResources::overwrite(&GeneratedResources::sample_name(file!(), "serialize_deserialize.json"))?;

    file.write_all(to_string_pretty(&original).map_serialization_err()?.as_bytes())?;
    file.seek(SeekFrom::Start(0))?;

    let serialized: String = read_to_string(&mut file)?;

    assert_eq!(serialized.to_string(), serialized);

    assert_eq!(
      serde_json::from_str::<AlifeAnomalousZone>(&serialized).map_serialization_err()?,
      original
    );

    Ok(())
  }
}
