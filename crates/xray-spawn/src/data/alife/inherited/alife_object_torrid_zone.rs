use serde::{Deserialize, Serialize};
use xray_chunk::{ChunkFieldReader, ChunkFieldWriter};
use xrf_error::{XrfError, XrfResult};
use xrf_ltx::{LtxImportExport, LtxRead, LtxSectionRead, LtxSectionWrite, LtxWrite};

use crate::data::alife::inherited::alife_object_custom_zone::AlifeObjectCustomZone;
use crate::data::alife::inherited::alife_object_motion::AlifeObjectMotion;
use crate::data::alife::packet::alife_packets_read_write::AlifePacketsReadWrite;
use crate::data::alife::packet::spawn_layout::SpawnLayout;
use crate::data::generic::last_spawn_time::LastSpawnTime;

#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AlifeObjectTorridZone {
  pub base: AlifeObjectCustomZone,
  pub motion: AlifeObjectMotion,
  pub last_spawn_time: LastSpawnTime,
}

impl AlifePacketsReadWrite for AlifeObjectTorridZone {
  /// Reads the zone from the chunk.
  fn read<S: ChunkFieldReader, U: ChunkFieldReader>(
    spawn: &mut S,
    update: &mut U,
    layout: SpawnLayout,
  ) -> XrfResult<Self> {
    Ok(Self {
      base: AlifeObjectCustomZone::read(spawn, update, layout)?,
      motion: spawn.read_xr()?,
      last_spawn_time: spawn.read_xr()?,
    })
  }

  /// Writes the zone into the chunk.
  fn write<S: ChunkFieldWriter, U: ChunkFieldWriter>(
    &self,
    spawn: &mut S,
    update: &mut U,
    layout: SpawnLayout,
  ) -> XrfResult {
    self.base.write(spawn, update, layout)?;
    spawn.write_xr(&self.motion)?;
    spawn.write_xr(&self.last_spawn_time)?;

    Ok(())
  }

  /// Imports the torrid zone from its LTX section.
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
      motion: AlifeObjectMotion::import(section_name, ltx)?,
      last_spawn_time: LastSpawnTime::from_str_optional(
        section.read_optional_field::<String>("last_spawn_time")?.as_deref(),
      )?,
    })
  }

  /// Exports the object into its LTX section.
  fn export(&self, section_name: &str, ltx: &mut impl LtxWrite, layout: SpawnLayout) -> XrfResult {
    self.base.export(section_name, ltx, layout)?;
    self.motion.export(section_name, ltx)?;

    ltx
      .with_section(section_name)
      .set("last_spawn_time", self.last_spawn_time.to_ltx_string());

    Ok(())
  }
}

#[cfg(test)]
mod tests {
  use xrf_error::XrfResult;

  use crate::data::alife::inherited::alife_object_abstract::AlifeObjectAbstract;
  use crate::data::alife::inherited::alife_object_custom_zone::AlifeObjectCustomZone;
  use crate::data::alife::inherited::alife_object_motion::AlifeObjectMotion;
  use crate::data::alife::inherited::alife_object_space_restrictor::AlifeObjectSpaceRestrictor;
  use crate::data::alife::inherited::alife_object_torrid_zone::AlifeObjectTorridZone;
  use crate::data::alife::packet::alife_packets_read_write::AlifePacketsReadWrite;
  use crate::data::alife::packet::spawn_layout::SpawnLayout;
  use crate::data::generic::last_spawn_time::LastSpawnTime;
  use crate::data::generic::time::Time;
  use crate::data::graph::game_vertex_id::GameVertexId;

  #[test]
  fn test_read_write() -> XrfResult {
    let original: AlifeObjectTorridZone = AlifeObjectTorridZone {
      base: AlifeObjectCustomZone {
        base: AlifeObjectSpaceRestrictor {
          base: AlifeObjectAbstract {
            game_vertex_id: GameVertexId(8469),
            distance: 85.323,
            direct_control: 203678,
            level_vertex_id: 8726,
            flags: 76,
            custom_data: String::from("custom-data"),
            story_id: 295786,
            spawn_story_id: 620,
          },
          shape: vec![],
          restrictor_type: 4,
        },
        max_power: 1.0,
        owner_id: 286,
        enabled_time: 1,
        disabled_time: 1,
        start_time_shift: 1,
      },
      motion: AlifeObjectMotion {
        motion_name: String::from("motion-name"),
      },
      last_spawn_time: LastSpawnTime::Set(Time {
        year: 12,
        month: 6,
        day: 3,
        hour: 24,
        minute: 3,
        second: 30,
        millis: 500,
      }),
    };

    assert_eq!(original.read_back(SpawnLayout::CALL_OF_PRIPYAT)?, (81, 0, original));

    Ok(())
  }
}
