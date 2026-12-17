use serde::{Deserialize, Serialize};
use xrf_chunk::{ChunkFieldReader, ChunkFieldWriter};
use xrf_error::{XrfError, XrfResult};
use xrf_ltx::{LtxRead, LtxWrite};

use crate::data::alife::inherited::alife_smart_zone::AlifeSmartZone;
use crate::data::alife::inherited::clear_sky::zone::clear_sky_combat_manager::ClearSkyCombatManager;
use crate::data::alife::packet::alife_packets_read_write::AlifePacketsReadWrite;
use crate::data::alife::packet::spawn_layout::SpawnLayout;
use crate::data::generic::script_absent_state::ScriptAbsentState;
use crate::data::generic::script_save_marker::ScriptSaveMarker;

/// A smart terrain as Clear Sky's `se_smart_terrain` saves one (`smart_terrain.script`): the smart zone's spawn fields,
/// then, under a save marker, its combat manager, the stalkers' jobs and the jobs' death times. A spawn holds no jobs
/// or death times, so their counts are read as empty and any other value is refused.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AlifeClearSkySmartTerrain {
  pub base: AlifeSmartZone,
  pub combat_manager: ClearSkyCombatManager,
}

impl AlifeClearSkySmartTerrain {
  /// The script class the trailing fields belong to, named in a refusal.
  const SCRIPT_CLASS: &'static str = "se_smart_terrain";

  /// The prefix of the combat manager's LTX keys.
  const COMBAT_PREFIX: &'static str = "smart_terrain.combat";
}

impl AlifePacketsReadWrite for AlifeClearSkySmartTerrain {
  /// Read the terrain's spawn fields. Its `STATE_Read` returns before its own under the Level Editor, so the editor's
  /// form ending at the smart zone takes the combat manager's constructor state.
  fn read<S: ChunkFieldReader, U: ChunkFieldReader>(
    spawn: &mut S,
    update: &mut U,
    layout: SpawnLayout,
  ) -> XrfResult<Self> {
    layout.ensure_clear_sky_script_version(Self::SCRIPT_CLASS)?;

    Ok(Self {
      base: AlifeSmartZone::read(spawn, update, layout)?,
      combat_manager: ScriptSaveMarker::read_or_constructed(
        spawn,
        Self::SCRIPT_CLASS,
        ClearSkyCombatManager::default,
        |spawn| {
          let combat_manager: ClearSkyCombatManager = spawn.read_xr()?;

          ScriptAbsentState::read_u8(spawn, Self::SCRIPT_CLASS, "stalkers' jobs count", 0)?;
          ScriptAbsentState::read_u8(spawn, Self::SCRIPT_CLASS, "jobs' death times count", 0)?;

          Ok(combat_manager)
        },
      )?,
    })
  }

  fn write<S: ChunkFieldWriter, U: ChunkFieldWriter>(
    &self,
    spawn: &mut S,
    update: &mut U,
    layout: SpawnLayout,
  ) -> XrfResult {
    layout.ensure_clear_sky_script_version(Self::SCRIPT_CLASS)?;

    self.base.write(spawn, update, layout)?;

    ScriptSaveMarker::write(spawn, Self::SCRIPT_CLASS, |spawn| {
      spawn.write_xr(&self.combat_manager)?;
      // No stalkers' jobs and no jobs' death times.
      spawn.write_u8(0)?;
      spawn.write_u8(0)
    })
  }

  fn import<L: LtxRead>(section_name: &str, ltx: &L, layout: SpawnLayout) -> XrfResult<Self> {
    layout.ensure_clear_sky_script_version(Self::SCRIPT_CLASS)?;

    let section: &L::Section = ltx.section(section_name).ok_or_else(|| {
      XrfError::invalid(format!(
        "ALife object '{}' should be defined in ltx file ({})",
        section_name,
        file!()
      ))
    })?;

    Ok(Self {
      base: AlifeSmartZone::import(section_name, ltx, layout)?,
      combat_manager: ClearSkyCombatManager::import(section, Self::COMBAT_PREFIX)?,
    })
  }

  fn export(&self, section_name: &str, ltx: &mut impl LtxWrite, layout: SpawnLayout) -> XrfResult {
    self.base.export(section_name, ltx, layout)?;
    self.combat_manager.export(section_name, Self::COMBAT_PREFIX, ltx);

    Ok(())
  }
}

#[cfg(test)]
mod tests {
  use xrf_chunk::{ChunkFieldReplay, ChunkReader, ChunkWriter, InMemoryChunkDataSource};
  use xrf_error::XrfResult;
  use xrf_ltx::Ltx;
  use xrf_math::{Sphere, Vector3d};

  use crate::data::alife::inherited::alife_object_abstract::AlifeObjectAbstract;
  use crate::data::alife::inherited::alife_object_space_restrictor::AlifeObjectSpaceRestrictor;
  use crate::data::alife::inherited::alife_smart_zone::AlifeSmartZone;
  use crate::data::alife::inherited::clear_sky::zone::alife_clear_sky_smart_terrain::AlifeClearSkySmartTerrain;
  use crate::data::alife::inherited::clear_sky::zone::clear_sky_combat_manager::ClearSkyCombatManager;
  use crate::data::alife::packet::alife_packets_read_write::AlifePacketsReadWrite;
  use crate::data::alife::packet::spawn_layout::SpawnLayout;
  use crate::data::alife::packet::zeroed_update_fields::ZeroedUpdateFields;
  use crate::data::generic::shape::Shape;

  fn new_terrain() -> AlifeClearSkySmartTerrain {
    AlifeClearSkySmartTerrain {
      base: AlifeSmartZone {
        base: AlifeObjectSpaceRestrictor {
          base: AlifeObjectAbstract {
            game_vertex_id: 1002,
            distance: 65.25,
            direct_control: 1,
            level_vertex_id: 3213,
            flags: 62,
            custom_data: String::from("[smart_terrain]\r\nsquad_id = 31"),
            story_id: u32::MAX,
            spawn_story_id: u32::MAX,
          },
          shape: vec![Shape::Sphere(Sphere {
            center: Vector3d::new(0.0, 0.0, 0.0),
            radius: 3.1,
          })],
          restrictor_type: 3,
        },
      },
      combat_manager: ClearSkyCombatManager::default(),
    }
  }

  // The terrain's own fields: the combat manager, two empty counts and the marker counting all of them.
  #[test]
  fn writes_the_tail_closed_by_its_marker() -> XrfResult {
    let original: AlifeClearSkySmartTerrain = new_terrain();
    let mut writer: ChunkWriter = ChunkWriter::new();

    original.write(&mut writer, &mut ChunkWriter::new(), SpawnLayout::CLEAR_SKY)?;

    assert_eq!(writer.buffer[writer.buffer.len() - 4..], [0, 0, 23, 0]);
    assert_eq!(
      original.read_back(SpawnLayout::CLEAR_SKY)?,
      (writer.buffer.len(), 0, original)
    );

    Ok(())
  }

  // A stalker holding a job would be followed by its record, which is not read.
  #[test]
  fn refuses_stalkers_holding_jobs() -> XrfResult {
    let mut writer: ChunkWriter = ChunkWriter::new();

    new_terrain().write(&mut writer, &mut ChunkWriter::new(), SpawnLayout::CLEAR_SKY)?;

    let jobs_at: usize = writer.buffer.len() - 4;

    writer.buffer[jobs_at] = 2;

    let error: String = AlifeClearSkySmartTerrain::read(
      &mut ChunkReader::<InMemoryChunkDataSource>::from_bytes(&writer.buffer)?,
      &mut ChunkFieldReplay::new(&mut ZeroedUpdateFields),
      SpawnLayout::CLEAR_SKY,
    )
    .expect_err("two stalkers holding jobs")
    .to_string();

    assert!(
      error.contains("se_smart_terrain holds stalkers' jobs count 2"),
      "{error}"
    );

    Ok(())
  }

  #[test]
  fn test_import_export() -> XrfResult {
    let mut original: AlifeClearSkySmartTerrain = new_terrain();
    let mut ltx: Ltx = Ltx::new();

    original.combat_manager.see_actor_enemy = Some(String::from("false"));
    original.export("data", &mut ltx, SpawnLayout::CLEAR_SKY)?;

    assert_eq!(
      AlifeClearSkySmartTerrain::import("data", &ltx, SpawnLayout::CLEAR_SKY)?,
      original
    );

    Ok(())
  }
}
