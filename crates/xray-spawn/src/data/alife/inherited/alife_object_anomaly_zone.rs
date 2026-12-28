use serde::{Deserialize, Serialize};
use xray_chunk::{ChunkFieldReader, ChunkFieldWriter};
use xrf_error::{XrfError, XrfResult};
use xrf_ltx::{LtxRead, LtxSectionRead, LtxSectionWrite, LtxWrite};

use crate::data::alife::inherited::alife_object_custom_zone::AlifeObjectCustomZone;
use crate::data::alife::packet::alife_packets_read_write::AlifePacketsReadWrite;
use crate::data::alife::packet::spawn_layout::SpawnLayout;

#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AlifeObjectAnomalyZone {
  pub base: AlifeObjectCustomZone,
  pub offline_interactive_radius: f32,
  pub artefact_spawn_count: u16,
  pub artefact_position_offset: u32,
}

impl AlifePacketsReadWrite for AlifeObjectAnomalyZone {
  /// Reads the anomaly zone from the chunk.
  fn read<S: ChunkFieldReader, U: ChunkFieldReader>(
    spawn: &mut S,
    update: &mut U,
    layout: SpawnLayout,
  ) -> XrfResult<Self> {
    Ok(Self {
      base: AlifeObjectCustomZone::read(spawn, update, layout)?,
      offline_interactive_radius: spawn.read_f32()?,
      artefact_spawn_count: spawn.read_u16()?,
      artefact_position_offset: spawn.read_u32()?,
    })
  }

  /// Writes the anomaly zone into the chunk.
  fn write<S: ChunkFieldWriter, U: ChunkFieldWriter>(
    &self,
    spawn: &mut S,
    update: &mut U,
    layout: SpawnLayout,
  ) -> XrfResult {
    self.base.write(spawn, update, layout)?;
    spawn.write_f32(self.offline_interactive_radius)?;
    spawn.write_u16(self.artefact_spawn_count)?;
    spawn.write_u32(self.artefact_position_offset)?;

    Ok(())
  }

  /// Imports the anomaly zone from its LTX section.
  fn import<L: LtxRead>(section_name: &str, ltx: &L, layout: SpawnLayout) -> XrfResult<Self> {
    let section: &L::Section = ltx.section(section_name).ok_or_else(|| {
      XrfError::invalid(format!(
        "ALife object '{}' should be defined in ltx file ({})",
        section_name,
        file!()
      ))
    })?;

    Ok(Self {
      base: AlifeObjectCustomZone::import(section_name, ltx, layout)?,
      offline_interactive_radius: section.read_field("anomaly_zone.offline_interactive_radius")?,
      artefact_spawn_count: section.read_field("anomaly_zone.artefact_spawn_count")?,
      artefact_position_offset: section.read_field("anomaly_zone.artefact_position_offset")?,
    })
  }

  /// Exports the object into its LTX section.
  fn export(&self, section_name: &str, ltx: &mut impl LtxWrite, layout: SpawnLayout) -> XrfResult {
    self.base.export(section_name, ltx, layout)?;

    ltx
      .with_section(section_name)
      .set(
        "anomaly_zone.offline_interactive_radius",
        self.offline_interactive_radius,
      )
      .set("anomaly_zone.artefact_spawn_count", self.artefact_spawn_count)
      .set("anomaly_zone.artefact_position_offset", self.artefact_position_offset);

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

  use crate::data::alife::inherited::alife_object_abstract::AlifeObjectAbstract;
  use crate::data::alife::inherited::alife_object_anomaly_zone::AlifeObjectAnomalyZone;
  use crate::data::alife::inherited::alife_object_custom_zone::AlifeObjectCustomZone;
  use crate::data::alife::inherited::alife_object_space_restrictor::AlifeObjectSpaceRestrictor;
  use crate::data::alife::packet::alife_packets_read_write::AlifePacketsReadWrite;
  use crate::data::alife::packet::spawn_layout::SpawnLayout;
  use crate::data::generic::shape::Shape;
  use crate::data::graph::game_vertex_id::GameVertexId;

  #[test]
  fn test_read_write() -> XrfResult {
    let original: AlifeObjectAnomalyZone = AlifeObjectAnomalyZone {
      base: AlifeObjectCustomZone {
        base: AlifeObjectSpaceRestrictor {
          base: AlifeObjectAbstract {
            game_vertex_id: GameVertexId(241),
            distance: 55.3,
            direct_control: 4,
            level_vertex_id: 87,
            flags: 12,
            custom_data: String::new(),
            story_id: 6211,
            spawn_story_id: 143,
          },
          shape: vec![
            Shape::Sphere(Sphere {
              center: Vector3d::new(0.5, 0.5, 0.5),
              radius: 1.0,
            }),
            Shape::Box(Affine3d {
              x_axis: Vector3d::new(4.1, 1.1, 32.1),
              y_axis: Vector3d::new(1.1, 2.2, 3.3),
              z_axis: Vector3d::new(4.0, 5.0, 1.4),
              translation: Vector3d::new(9.2, 8.3, 1.0),
            }),
          ],
          restrictor_type: 4,
        },
        max_power: 255.33,
        owner_id: 1,
        enabled_time: 3312,
        disabled_time: 521,
        start_time_shift: 250,
      },
      offline_interactive_radius: -3231.1,
      artefact_spawn_count: 3,
      artefact_position_offset: 5,
    };

    assert_eq!(original.read_back(SpawnLayout::CALL_OF_PRIPYAT)?, (125, 0, original));

    Ok(())
  }

  #[test]
  fn test_import_export() -> XrfResult {
    let ltx_filename: String = GeneratedResources::sample_name(file!(), "import_export.ltx");
    let mut ltx: Ltx = Ltx::new();

    let original: AlifeObjectAnomalyZone = AlifeObjectAnomalyZone {
      base: AlifeObjectCustomZone {
        base: AlifeObjectSpaceRestrictor {
          base: AlifeObjectAbstract {
            game_vertex_id: GameVertexId(4),
            distance: 250.3,
            direct_control: 40,
            level_vertex_id: 70,
            flags: 32,
            custom_data: String::new(),
            story_id: 523,
            spawn_story_id: 11,
          },
          shape: vec![
            Shape::Sphere(Sphere {
              center: Vector3d::new(0.5, 0.5, 0.5),
              radius: 1.0,
            }),
            Shape::Box(Affine3d {
              x_axis: Vector3d::new(40.1, 1.1, 32.1),
              y_axis: Vector3d::new(1.1, 2.2, 30.3),
              z_axis: Vector3d::new(4.0, 50.0, 1.4),
              translation: Vector3d::new(90.2, 8.3, 1.0),
            }),
          ],
          restrictor_type: 4,
        },
        max_power: 29.003,
        owner_id: 10,
        enabled_time: 47,
        disabled_time: 63,
        start_time_shift: 3614,
      },
      offline_interactive_radius: -25.1,
      artefact_spawn_count: 6,
      artefact_position_offset: 5,
    };

    original.export("data", &mut ltx, SpawnLayout::CALL_OF_PRIPYAT)?;

    ltx.write_to(&mut GeneratedResources::overwrite(&ltx_filename)?)?;

    let source: Ltx = Ltx::read_from_path(GeneratedResources::path(&ltx_filename))?;

    assert_eq!(
      AlifeObjectAnomalyZone::import("data", &source, SpawnLayout::CALL_OF_PRIPYAT)?,
      original
    );

    Ok(())
  }

  #[test]
  fn test_serialize_deserialize() -> XrfResult {
    let original: AlifeObjectAnomalyZone = AlifeObjectAnomalyZone {
      base: AlifeObjectCustomZone {
        base: AlifeObjectSpaceRestrictor {
          base: AlifeObjectAbstract {
            game_vertex_id: GameVertexId(241),
            distance: 55.3,
            direct_control: 4,
            level_vertex_id: 87,
            flags: 12,
            custom_data: String::new(),
            story_id: 6211,
            spawn_story_id: 143,
          },
          shape: vec![
            Shape::Sphere(Sphere {
              center: Vector3d::new(0.5, 0.5, 0.5),
              radius: 1.0,
            }),
            Shape::Box(Affine3d {
              x_axis: Vector3d::new(24.1, 10.1, 32.1),
              y_axis: Vector3d::new(21.1, 20.2, 13.3),
              z_axis: Vector3d::new(24.0, 50.0, 11.4),
              translation: Vector3d::new(29.2, 80.3, 11.0),
            }),
          ],
          restrictor_type: 4,
        },
        max_power: 255.33,
        owner_id: 31,
        enabled_time: 74,
        disabled_time: 475,
        start_time_shift: 8,
      },
      offline_interactive_radius: -2.1,
      artefact_spawn_count: 6,
      artefact_position_offset: 55,
    };

    let mut file: File =
      GeneratedResources::overwrite(&GeneratedResources::sample_name(file!(), "serialize_deserialize.json"))?;

    file.write_all(to_string_pretty(&original).map_serialization_err()?.as_bytes())?;
    file.seek(SeekFrom::Start(0))?;

    let serialized: String = read_to_string(&mut file)?;

    assert_eq!(serialized.to_string(), serialized);

    assert_eq!(
      serde_json::from_str::<AlifeObjectAnomalyZone>(&serialized).map_serialization_err()?,
      original
    );

    Ok(())
  }
}
