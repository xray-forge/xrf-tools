use serde::{Deserialize, Serialize};
use xray_chunk::{ChunkFieldReader, ChunkFieldWriter};
use xrf_error::{XrfError, XrfResult};
use xrf_ltx::{Ltx, LtxRead, LtxSectionRead, LtxSectionWrite, LtxWrite};

use crate::data::alife::inherited::alife_object_space_restrictor::AlifeObjectSpaceRestrictor;
use crate::data::alife::packet::alife_packets_read_write::AlifePacketsReadWrite;
use crate::data::alife::packet::spawn_layout::SpawnLayout;

#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AlifeObjectCustomZone {
  pub base: AlifeObjectSpaceRestrictor,
  pub max_power: f32,
  pub owner_id: u32,
  pub enabled_time: u32,
  pub disabled_time: u32,
  pub start_time_shift: u32,
}

impl AlifeObjectCustomZone {
  /// Returns whether custom data turns on `always_fast` in its `[fast_mode]` section, so the zone never switches to
  /// slow updates however far the actor is (`CCustomZone::net_Spawn`).
  pub fn is_always_fast(&self) -> bool {
    let custom_data: &str = &self.base.base.custom_data;

    !custom_data.trim().is_empty()
      && Ltx::read_from_str(custom_data)
        .ok()
        .and_then(|ltx| {
          ltx
            .section("fast_mode")
            .and_then(|section| section.get_bool("always_fast"))
        })
        .unwrap_or(false)
  }
}

impl AlifePacketsReadWrite for AlifeObjectCustomZone {
  /// Reads the custom zone from the chunk.
  fn read<S: ChunkFieldReader, U: ChunkFieldReader>(
    spawn: &mut S,
    update: &mut U,
    layout: SpawnLayout,
  ) -> XrfResult<Self> {
    Ok(Self {
      base: AlifeObjectSpaceRestrictor::read(spawn, update, layout)?,
      max_power: spawn.read_f32()?,
      owner_id: spawn.read_u32()?,
      enabled_time: spawn.read_u32()?,
      disabled_time: spawn.read_u32()?,
      start_time_shift: spawn.read_u32()?,
    })
  }

  /// Writes the custom zone into the chunk.
  fn write<S: ChunkFieldWriter, U: ChunkFieldWriter>(
    &self,
    spawn: &mut S,
    update: &mut U,
    layout: SpawnLayout,
  ) -> XrfResult {
    self.base.write(spawn, update, layout)?;
    spawn.write_f32(self.max_power)?;
    spawn.write_u32(self.owner_id)?;
    spawn.write_u32(self.enabled_time)?;
    spawn.write_u32(self.disabled_time)?;
    spawn.write_u32(self.start_time_shift)?;

    Ok(())
  }

  /// Imports the custom zone from its LTX section.
  fn import<L: LtxRead>(section_name: &str, ltx: &L, layout: SpawnLayout) -> XrfResult<Self> {
    let section: &L::Section = ltx.section(section_name).ok_or_else(|| {
      XrfError::invalid(format!(
        "ALife object '{}' should be defined in ltx file ({})",
        section_name,
        file!()
      ))
    })?;

    Ok(Self {
      base: AlifeObjectSpaceRestrictor::import(section_name, ltx, layout)?,
      max_power: section.read_field("custom_zone.max_power")?,
      owner_id: section.read_field("custom_zone.owner_id")?,
      enabled_time: section.read_field("custom_zone.enabled_time")?,
      disabled_time: section.read_field("custom_zone.disabled_time")?,
      start_time_shift: section.read_field("custom_zone.start_time_shift")?,
    })
  }

  /// Exports the object into its LTX section.
  fn export(&self, section_name: &str, ltx: &mut impl LtxWrite, layout: SpawnLayout) -> XrfResult {
    self.base.export(section_name, ltx, layout)?;

    ltx
      .with_section(section_name)
      .set("custom_zone.max_power", self.max_power)
      .set("custom_zone.owner_id", self.owner_id)
      .set("custom_zone.enabled_time", self.enabled_time)
      .set("custom_zone.disabled_time", self.disabled_time)
      .set("custom_zone.start_time_shift", self.start_time_shift);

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
  use crate::data::alife::inherited::alife_object_custom_zone::AlifeObjectCustomZone;
  use crate::data::alife::inherited::alife_object_space_restrictor::AlifeObjectSpaceRestrictor;
  use crate::data::alife::packet::alife_packets_read_write::AlifePacketsReadWrite;
  use crate::data::alife::packet::spawn_layout::SpawnLayout;
  use crate::data::generic::shape::Shape;
  use crate::data::graph::game_vertex_id::GameVertexId;

  #[test]
  fn test_read_write() -> XrfResult {
    let original: AlifeObjectCustomZone = AlifeObjectCustomZone {
      base: AlifeObjectSpaceRestrictor {
        base: AlifeObjectAbstract {
          game_vertex_id: GameVertexId(42343),
          distance: 255.4,
          direct_control: 3,
          level_vertex_id: 1003,
          flags: 32,
          custom_data: String::from("custom-data"),
          story_id: 441,
          spawn_story_id: 254,
        },
        shape: vec![
          Shape::Sphere(Sphere {
            center: Vector3d::new(2.5, 3.5, 1.5),
            radius: 1.0,
          }),
          Shape::Box(Affine3d {
            x_axis: Vector3d::new(1.1, 1.1, 3.1),
            y_axis: Vector3d::new(1.1, 2.2, 3.3),
            z_axis: Vector3d::new(4.0, 5.0, 6.4),
            translation: Vector3d::new(9.2, 8.3, 7.0),
          }),
        ],
        restrictor_type: 3,
      },
      max_power: 2.0,
      owner_id: 553,
      enabled_time: 100,
      disabled_time: 220,
      start_time_shift: 300,
    };

    assert_eq!(original.read_back(SpawnLayout::CALL_OF_PRIPYAT)?, (126, 0, original));

    Ok(())
  }

  #[test]
  fn test_import_export() -> XrfResult {
    let ltx_filename: String = GeneratedResources::sample_name(file!(), "import_export.ltx");
    let mut ltx: Ltx = Ltx::new();

    let original: AlifeObjectCustomZone = AlifeObjectCustomZone {
      base: AlifeObjectSpaceRestrictor {
        base: AlifeObjectAbstract {
          game_vertex_id: GameVertexId(14),
          distance: 25.4,
          direct_control: 5,
          level_vertex_id: 362,
          flags: 16,
          custom_data: String::from("custom-data"),
          story_id: 45,
          spawn_story_id: 52,
        },
        shape: vec![
          Shape::Sphere(Sphere {
            center: Vector3d::new(2.5, 3.5, 1.5),
            radius: 1.0,
          }),
          Shape::Box(Affine3d {
            x_axis: Vector3d::new(11.1, 21.1, 33.1),
            y_axis: Vector3d::new(11.1, 22.2, 33.3),
            z_axis: Vector3d::new(14.0, 25.0, 36.4),
            translation: Vector3d::new(19.2, 28.3, 37.0),
          }),
        ],
        restrictor_type: 3,
      },
      max_power: 2.0,
      owner_id: 53,
      enabled_time: 25,
      disabled_time: 677,
      start_time_shift: 63,
    };

    original.export("data", &mut ltx, SpawnLayout::CALL_OF_PRIPYAT)?;

    ltx.write_to(&mut GeneratedResources::overwrite(&ltx_filename)?)?;

    let source: Ltx = Ltx::read_from_path(GeneratedResources::path(&ltx_filename))?;

    assert_eq!(
      AlifeObjectCustomZone::import("data", &source, SpawnLayout::CALL_OF_PRIPYAT)?,
      original
    );

    Ok(())
  }

  #[test]
  fn test_serialize_deserialize() -> XrfResult {
    let original: AlifeObjectCustomZone = AlifeObjectCustomZone {
      base: AlifeObjectSpaceRestrictor {
        base: AlifeObjectAbstract {
          game_vertex_id: GameVertexId(14),
          distance: 25.4,
          direct_control: 5,
          level_vertex_id: 55,
          flags: 16,
          custom_data: String::from("custom-data"),
          story_id: 45,
          spawn_story_id: 52,
        },
        shape: vec![
          Shape::Sphere(Sphere {
            center: Vector3d::new(22.5, 13.5, 31.5),
            radius: 15.0,
          }),
          Shape::Box(Affine3d {
            x_axis: Vector3d::new(25.1, 21.1, 33.1),
            y_axis: Vector3d::new(25.1, 22.2, 33.3),
            z_axis: Vector3d::new(25.0, 25.0, 36.4),
            translation: Vector3d::new(25.2, 28.3, 37.0),
          }),
        ],
        restrictor_type: 3,
      },
      max_power: 2.0,
      owner_id: 6,
      enabled_time: 12,
      disabled_time: 251,
      start_time_shift: 45,
    };

    let mut file: File =
      GeneratedResources::overwrite(&GeneratedResources::sample_name(file!(), "serialize_deserialize.json"))?;

    file.write_all(to_string_pretty(&original).map_serialization_err()?.as_bytes())?;
    file.seek(SeekFrom::Start(0))?;

    let serialized: String = read_to_string(&mut file)?;

    assert_eq!(serialized.to_string(), serialized);

    assert_eq!(
      serde_json::from_str::<AlifeObjectCustomZone>(&serialized).map_serialization_err()?,
      original
    );

    Ok(())
  }

  #[test]
  fn is_always_fast_only_where_its_custom_data_switches_fast_mode_on() {
    let zone = |custom_data: &str| AlifeObjectCustomZone {
      base: AlifeObjectSpaceRestrictor {
        base: AlifeObjectAbstract {
          game_vertex_id: GameVertexId(0),
          distance: 0.0,
          direct_control: 0,
          level_vertex_id: 0,
          flags: 0,
          custom_data: String::from(custom_data),
          story_id: 0,
          spawn_story_id: 0,
        },
        shape: Vec::new(),
        restrictor_type: 0,
      },
      max_power: 0.0,
      owner_id: 0,
      enabled_time: 0,
      disabled_time: 0,
      start_time_shift: 0,
    };

    assert!(zone("[fast_mode]\nalways_fast = true\n").is_always_fast());
    assert!(!zone("[fast_mode]\nalways_fast = false\n").is_always_fast());
    assert!(!zone("[other]\nalways_fast = true\n").is_always_fast());
    assert!(!zone("").is_always_fast());
  }
}
