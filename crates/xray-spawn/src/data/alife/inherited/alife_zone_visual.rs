use serde::{Deserialize, Serialize};
use xray_chunk::{ChunkFieldReader, ChunkFieldWriter};
use xrf_error::{XrfError, XrfResult};
use xrf_ltx::{LtxImportExport, LtxRead, LtxSectionRead, LtxSectionWrite, LtxWrite};

use crate::data::alife::inherited::alife_object_anomaly_zone::AlifeObjectAnomalyZone;
use crate::data::alife::inherited::alife_object_visual::AlifeObjectVisual;
use crate::data::alife::packet::alife_packets_read_write::AlifePacketsReadWrite;
use crate::data::alife::packet::spawn_layout::SpawnLayout;
use crate::data::generic::last_spawn_time::LastSpawnTime;

#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AlifeZoneVisual {
  pub base: AlifeObjectAnomalyZone,
  pub visual: AlifeObjectVisual,
  /// Idle animation of the zone (`CSE_Visual::startup_animation`).
  pub idle_animation: String,
  pub attack_animation: String,
  pub last_spawn_time: LastSpawnTime,
}

impl AlifePacketsReadWrite for AlifeZoneVisual {
  /// Reads the visual zone from the chunk.
  fn read<S: ChunkFieldReader, U: ChunkFieldReader>(
    spawn: &mut S,
    update: &mut U,
    layout: SpawnLayout,
  ) -> XrfResult<Self> {
    Ok(Self {
      base: AlifeObjectAnomalyZone::read(spawn, update, layout)?,
      visual: spawn.read_xr()?,
      idle_animation: spawn.read_w1251_string()?,
      attack_animation: spawn.read_w1251_string()?,
      last_spawn_time: spawn.read_xr()?,
    })
  }

  /// Writes the visual zone into the chunk.
  fn write<S: ChunkFieldWriter, U: ChunkFieldWriter>(
    &self,
    spawn: &mut S,
    update: &mut U,
    layout: SpawnLayout,
  ) -> XrfResult {
    self.base.write(spawn, update, layout)?;
    spawn.write_xr(&self.visual)?;
    spawn.write_w1251_string(&self.idle_animation)?;
    spawn.write_w1251_string(&self.attack_animation)?;
    spawn.write_xr(&self.last_spawn_time)?;

    Ok(())
  }

  /// Imports the visual zone from its LTX section.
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
      visual: AlifeObjectVisual::import(section_name, ltx)?,
      idle_animation: section.read_field("zone_visual.idle_animation")?,
      attack_animation: section.read_field("zone_visual.attack_animation")?,
      last_spawn_time: LastSpawnTime::from_str_optional(
        section
          .read_optional_field::<String>("zone_visual.last_spawn_time")?
          .as_deref(),
      )?,
    })
  }

  /// Exports the object into its LTX section.
  fn export(&self, section_name: &str, ltx: &mut impl LtxWrite, layout: SpawnLayout) -> XrfResult {
    self.base.export(section_name, ltx, layout)?;
    self.visual.export(section_name, ltx)?;

    ltx
      .with_section(section_name)
      .set("zone_visual.idle_animation", &self.idle_animation)
      .set("zone_visual.attack_animation", &self.attack_animation)
      .set("zone_visual.last_spawn_time", self.last_spawn_time.to_ltx_string());

    Ok(())
  }
}

#[cfg(test)]
mod tests {
  use xrf_error::XrfResult;
  use xrf_math::{Affine3d, Sphere, Vector3d};

  use crate::data::alife::inherited::alife_object_abstract::AlifeObjectAbstract;
  use crate::data::alife::inherited::alife_object_anomaly_zone::AlifeObjectAnomalyZone;
  use crate::data::alife::inherited::alife_object_custom_zone::AlifeObjectCustomZone;
  use crate::data::alife::inherited::alife_object_space_restrictor::AlifeObjectSpaceRestrictor;
  use crate::data::alife::inherited::alife_object_visual::AlifeObjectVisual;
  use crate::data::alife::inherited::alife_zone_visual::AlifeZoneVisual;
  use crate::data::alife::packet::alife_packets_read_write::AlifePacketsReadWrite;
  use crate::data::alife::packet::spawn_layout::SpawnLayout;
  use crate::data::generic::last_spawn_time::LastSpawnTime;
  use crate::data::generic::shape::Shape;
  use crate::data::generic::time::Time;
  use crate::data::graph::game_vertex_id::GameVertexId;

  #[test]
  fn test_read_write_empty() -> XrfResult {
    let original: AlifeZoneVisual = AlifeZoneVisual {
      base: AlifeObjectAnomalyZone {
        base: AlifeObjectCustomZone {
          base: AlifeObjectSpaceRestrictor {
            base: AlifeObjectAbstract {
              game_vertex_id: GameVertexId(465),
              distance: 6.125,
              direct_control: 1,
              level_vertex_id: 2135,
              flags: 253,
              custom_data: String::from("custom_data"),
              story_id: 364,
              spawn_story_id: 754,
            },
            shape: vec![
              Shape::Sphere(Sphere {
                center: Vector3d::new(53.5, 50.5, 11.5),
                radius: 2.0,
              }),
              Shape::Box(Affine3d {
                x_axis: Vector3d::new(51.5, 71.1, 53.1),
                y_axis: Vector3d::new(51.1, 72.2, 53.3),
                z_axis: Vector3d::new(54.0, 75.0, 56.4),
                translation: Vector3d::new(59.2, 78.3, 53.0),
              }),
            ],
            restrictor_type: 2,
          },
          max_power: 36.0,
          owner_id: 63,
          enabled_time: 636,
          disabled_time: 266,
          start_time_shift: 6,
        },
        offline_interactive_radius: 3.255,
        artefact_spawn_count: 36,
        artefact_position_offset: 25,
      },
      visual: AlifeObjectVisual {
        visual_name: String::from("name"),
        visual_flags: 65,
      },
      idle_animation: String::new(),
      attack_animation: String::new(),
      last_spawn_time: LastSpawnTime::Unset,
    };

    assert_eq!(original.read_back(SpawnLayout::CALL_OF_PRIPYAT)?, (145, 0, original));

    Ok(())
  }

  #[test]
  fn test_read_write() -> XrfResult {
    let original: AlifeZoneVisual = AlifeZoneVisual {
      base: AlifeObjectAnomalyZone {
        base: AlifeObjectCustomZone {
          base: AlifeObjectSpaceRestrictor {
            base: AlifeObjectAbstract {
              game_vertex_id: GameVertexId(4500),
              distance: 3.125,
              direct_control: 1,
              level_vertex_id: 40,
              flags: 33,
              custom_data: String::from("custom_data"),
              story_id: 420,
              spawn_story_id: 101,
            },
            shape: vec![
              Shape::Sphere(Sphere {
                center: Vector3d::new(3.5, 0.5, 11.5),
                radius: 1.0,
              }),
              Shape::Box(Affine3d {
                x_axis: Vector3d::new(1.5, 1.1, 3.1),
                y_axis: Vector3d::new(1.1, 2.2, 3.3),
                z_axis: Vector3d::new(4.0, 5.0, 6.4),
                translation: Vector3d::new(9.2, 8.3, 3.0),
              }),
            ],
            restrictor_type: 2,
          },
          max_power: 12.0,
          owner_id: 638,
          enabled_time: 100,
          disabled_time: 253,
          start_time_shift: 40,
        },
        offline_interactive_radius: 274.621,
        artefact_spawn_count: 3,
        artefact_position_offset: 40,
      },
      visual: AlifeObjectVisual {
        visual_name: String::from("visual_name"),
        visual_flags: 36,
      },
      idle_animation: String::from("idle_animation"),
      attack_animation: String::from("attack_animation"),
      last_spawn_time: LastSpawnTime::Set(Time::new_mock()),
    };

    assert_eq!(original.read_back(SpawnLayout::CALL_OF_PRIPYAT)?, (190, 0, original));

    Ok(())
  }
}
