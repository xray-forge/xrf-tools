use serde::{Deserialize, Serialize};
use xray_chunk::{ChunkFieldReader, ChunkFieldWriter};
use xrf_error::{XrfError, XrfResult};
use xrf_ltx::{LtxRead, LtxSectionRead, LtxSectionWrite, LtxWrite};

use crate::data::alife::inherited::alife_object_online_offline_group::AlifeObjectOnlineOfflineGroup;
use crate::data::alife::packet::alife_packets_read_write::AlifePacketsReadWrite;
use crate::data::alife::packet::spawn_layout::SpawnLayout;
use crate::data::generic::script_save_marker::ScriptSaveMarker;
use crate::data::generic::script_to_string::ScriptToString;

/// A squad as its script class `sim_squad_scripted` saves it (`Squad` in xrf-engine).
///
/// The spawn packet adds four `tostring` strings closed by a save marker: the target, the respawn point, the respawn
/// section and the smart terrain. The update packet adds nothing.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AlifeSquad {
  pub base: AlifeObjectOnlineOfflineGroup,
  /// Object the squad moves to, `current_target_id`.
  pub current_target_id: Option<u32>,
  /// Smart terrain that respawns the squad, `respawn_point_id`.
  pub respawn_point_id: Option<u32>,
  /// Respawn section the squad came from, `respawn_point_prop_section`.
  pub respawn_point_section: Option<String>,
  /// Smart terrain the squad is assigned to, `smart_id` (`assignedTerrainId` in xrf-engine).
  pub assigned_terrain_id: Option<u32>,
}

impl AlifeSquad {
  /// Script class name used in save marker errors.
  const SCRIPT_CLASS: &'static str = "sim_squad_scripted";

  /// Names of the ids used in errors.
  const TARGET: &'static str = "Squad target";
  const RESPAWN_POINT: &'static str = "Squad respawn point";
  const ASSIGNED_TERRAIN: &'static str = "Squad smart terrain";
}

impl AlifePacketsReadWrite for AlifeSquad {
  /// Reads the squad from the chunk.
  fn read<S: ChunkFieldReader, U: ChunkFieldReader>(
    spawn: &mut S,
    update: &mut U,
    layout: SpawnLayout,
  ) -> XrfResult<Self> {
    let base: AlifeObjectOnlineOfflineGroup = AlifeObjectOnlineOfflineGroup::read(spawn, update, layout)?;

    ScriptSaveMarker::read(spawn, Self::SCRIPT_CLASS, |spawn| {
      Ok(Self {
        base,
        current_target_id: ScriptToString::parse_id(&spawn.read_w1251_string()?, Self::TARGET)?,
        respawn_point_id: ScriptToString::parse_id(&spawn.read_w1251_string()?, Self::RESPAWN_POINT)?,
        respawn_point_section: ScriptToString::parse_text(spawn.read_w1251_string()?),
        assigned_terrain_id: ScriptToString::parse_id(&spawn.read_w1251_string()?, Self::ASSIGNED_TERRAIN)?,
      })
    })
  }

  /// Writes the squad into the chunk.
  fn write<S: ChunkFieldWriter, U: ChunkFieldWriter>(
    &self,
    spawn: &mut S,
    update: &mut U,
    layout: SpawnLayout,
  ) -> XrfResult {
    self.base.write(spawn, update, layout)?;

    ScriptSaveMarker::write(spawn, Self::SCRIPT_CLASS, |spawn| {
      spawn.write_w1251_string(&ScriptToString::format_id(self.current_target_id))?;
      spawn.write_w1251_string(&ScriptToString::format_id(self.respawn_point_id))?;
      spawn.write_w1251_string(ScriptToString::format_text(self.respawn_point_section.as_deref()))?;
      spawn.write_w1251_string(&ScriptToString::format_id(self.assigned_terrain_id))?;

      Ok(())
    })
  }

  /// Imports the squad from its LTX section.
  fn import<L: LtxRead>(section_name: &str, ltx: &L, layout: SpawnLayout) -> XrfResult<Self> {
    let section: &L::Section = ltx.section(section_name).ok_or_else(|| {
      XrfError::invalid(format!(
        "ALife object '{}' should be defined in ltx file ({})",
        section_name,
        file!()
      ))
    })?;

    Ok(Self {
      base: AlifeObjectOnlineOfflineGroup::import(section_name, ltx, layout)?,
      current_target_id: ScriptToString::parse_id(
        &section.read_field::<String>("squad.current_target_id")?,
        Self::TARGET,
      )?,
      respawn_point_id: ScriptToString::parse_id(
        &section.read_field::<String>("squad.respawn_point_id")?,
        Self::RESPAWN_POINT,
      )?,
      respawn_point_section: ScriptToString::parse_text(section.read_field("squad.respawn_point_section")?),
      assigned_terrain_id: ScriptToString::parse_id(
        &section.read_field::<String>("squad.assigned_terrain_id")?,
        Self::ASSIGNED_TERRAIN,
      )?,
    })
  }

  /// Exports the object into its LTX section, each value as the string the script writes.
  fn export(&self, section_name: &str, ltx: &mut impl LtxWrite, layout: SpawnLayout) -> XrfResult {
    self.base.export(section_name, ltx, layout)?;

    ltx
      .with_section(section_name)
      .set(
        "squad.current_target_id",
        ScriptToString::format_id(self.current_target_id),
      )
      .set(
        "squad.respawn_point_id",
        ScriptToString::format_id(self.respawn_point_id),
      )
      .set(
        "squad.respawn_point_section",
        ScriptToString::format_text(self.respawn_point_section.as_deref()),
      )
      .set(
        "squad.assigned_terrain_id",
        ScriptToString::format_id(self.assigned_terrain_id),
      );

    Ok(())
  }
}

#[cfg(test)]
mod tests {
  use xray_chunk::ChunkWriter;
  use xrf_error::{MapXrfErr, XrfResult};
  use xrf_ltx::Ltx;

  use crate::data::alife::inherited::alife_object_online_offline_group::AlifeObjectOnlineOfflineGroup;
  use crate::data::alife::inherited::alife_squad::AlifeSquad;
  use crate::data::alife::packet::alife_packets_read_write::AlifePacketsReadWrite;
  use crate::data::alife::packet::spawn_layout::SpawnLayout;

  fn new_object() -> AlifeSquad {
    AlifeSquad {
      base: AlifeObjectOnlineOfflineGroup::new_mock(vec![]),
      current_target_id: None,
      respawn_point_id: Some(812),
      respawn_point_section: Some(String::from("spawn_stalker")),
      assigned_terrain_id: None,
    }
  }

  // Four strings after the group, closed by a marker with their size.
  #[test]
  fn test_read_write() -> XrfResult {
    let original: AlifeSquad = new_object();
    let mut writer: ChunkWriter = ChunkWriter::new();

    original.write(&mut writer, &mut ChunkWriter::new(), SpawnLayout::CALL_OF_PRIPYAT)?;

    assert_eq!(&writer.buffer[31..], b"nil\0812\0spawn_stalker\0nil\0\x1a\0".as_slice());
    assert_eq!(
      original.read_back(SpawnLayout::CALL_OF_PRIPYAT)?,
      (writer.buffer.len(), 0, original)
    );

    Ok(())
  }

  #[test]
  fn test_import_export() -> XrfResult {
    let original: AlifeSquad = new_object();
    let mut ltx: Ltx = Ltx::new();

    original.export("data", &mut ltx, SpawnLayout::CALL_OF_PRIPYAT)?;

    assert_eq!(
      AlifeSquad::import("data", &ltx, SpawnLayout::CALL_OF_PRIPYAT)?,
      original
    );

    Ok(())
  }

  #[test]
  fn test_serialize_deserialize() -> XrfResult {
    let original: AlifeSquad = new_object();

    assert_eq!(
      serde_json::from_str::<AlifeSquad>(&serde_json::to_string(&original).map_serialization_err()?)
        .map_serialization_err()?,
      original
    );

    Ok(())
  }
}
