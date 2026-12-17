use serde::{Deserialize, Serialize};
use xrf_chunk::{ChunkFieldReader, ChunkFieldWriter};
use xrf_error::{XrfError, XrfResult};
use xrf_ltx::{LtxRead, LtxSectionRead, LtxSectionWrite, LtxWrite};

use crate::data::alife::inherited::alife_smart_zone::AlifeSmartZone;
use crate::data::alife::packet::alife_packets_read_write::AlifePacketsReadWrite;
use crate::data::alife::packet::spawn_layout::SpawnLayout;
use crate::data::generic::script_absent_state::ScriptAbsentState;
use crate::data::generic::script_save_marker::ScriptSaveMarker;

/// A faction as Clear Sky's `se_sim_faction` saves one (`sim_faction.script`), the class Clear Sky registers for
/// `SFACTION`: the smart zone's spawn fields, then, under a save marker, whether the player leads it, whether its start
/// position was filled, its expansion level, its last spawn time and four tables.
///
/// A running simulation fills the time and the tables (squad targets, random tasks, attack counts, squads); a spawn
/// holds `nil` and four empty tables, which are read as such, and any other value is refused. The time is
/// `utils.w_CTime`'s Clear Sky form, whose `nil` is a lone 255.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AlifeClearSkySimFaction {
  pub base: AlifeSmartZone,
  /// `community_player`, a `w_bool`.
  pub community_player: u8,
  /// `start_position_filled`, a `w_bool`.
  pub start_position_filled: u8,
  pub current_expansion_level: u8,
}

impl AlifeClearSkySimFaction {
  /// The script class the trailing fields belong to, named in a refusal.
  const SCRIPT_CLASS: &'static str = "se_sim_faction";

  /// `utils.w_CTime`'s byte for a `nil` time.
  const NIL_TIME: u8 = u8::MAX;

  /// What the script class's constructor holds, which the Level Editor's form takes in place of saved fields.
  const CONSTRUCTED: [u8; 3] = [0, 0, 0];
}

impl AlifePacketsReadWrite for AlifeClearSkySimFaction {
  /// Read the faction's spawn fields. Its `STATE_Read` returns before its own under the Level Editor, so the editor's
  /// form ending at the smart zone takes the constructor's values.
  fn read<S: ChunkFieldReader, U: ChunkFieldReader>(
    spawn: &mut S,
    update: &mut U,
    layout: SpawnLayout,
  ) -> XrfResult<Self> {
    layout.ensure_clear_sky_script_version(Self::SCRIPT_CLASS)?;

    let base: AlifeSmartZone = AlifeSmartZone::read(spawn, update, layout)?;
    let [community_player, start_position_filled, current_expansion_level] = ScriptSaveMarker::read_or_constructed(
      spawn,
      Self::SCRIPT_CLASS,
      || Self::CONSTRUCTED,
      |spawn| {
        let fields: [u8; 3] = [spawn.read_u8()?, spawn.read_u8()?, spawn.read_u8()?];

        ScriptAbsentState::read_u8(spawn, Self::SCRIPT_CLASS, "last spawn time", Self::NIL_TIME)?;
        ScriptAbsentState::read_u8(spawn, Self::SCRIPT_CLASS, "squads' targets count", 0)?;
        ScriptAbsentState::read_u8(spawn, Self::SCRIPT_CLASS, "random tasks count", 0)?;
        ScriptAbsentState::read_u8(spawn, Self::SCRIPT_CLASS, "attack counts count", 0)?;
        ScriptAbsentState::read_u16(spawn, Self::SCRIPT_CLASS, "squads count", 0)?;

        Ok(fields)
      },
    )?;

    Ok(Self {
      base,
      community_player,
      start_position_filled,
      current_expansion_level,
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
      spawn.write_u8(self.community_player)?;
      spawn.write_u8(self.start_position_filled)?;
      spawn.write_u8(self.current_expansion_level)?;
      spawn.write_u8(Self::NIL_TIME)?;
      // No squads' targets, random tasks, attack counts or squads.
      spawn.write_u8(0)?;
      spawn.write_u8(0)?;
      spawn.write_u8(0)?;
      spawn.write_u16(0)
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
      community_player: section.read_field("sim_faction.community_player")?,
      start_position_filled: section.read_field("sim_faction.start_position_filled")?,
      current_expansion_level: section.read_field("sim_faction.current_expansion_level")?,
    })
  }

  fn export(&self, section_name: &str, ltx: &mut impl LtxWrite, layout: SpawnLayout) -> XrfResult {
    self.base.export(section_name, ltx, layout)?;

    ltx
      .with_section(section_name)
      .set("sim_faction.community_player", self.community_player)
      .set("sim_faction.start_position_filled", self.start_position_filled)
      .set("sim_faction.current_expansion_level", self.current_expansion_level);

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
  use crate::data::alife::inherited::clear_sky::zone::alife_clear_sky_sim_faction::AlifeClearSkySimFaction;
  use crate::data::alife::packet::alife_packets_read_write::AlifePacketsReadWrite;
  use crate::data::alife::packet::spawn_layout::SpawnLayout;
  use crate::data::alife::packet::zeroed_update_fields::ZeroedUpdateFields;
  use crate::data::generic::shape::Shape;

  fn new_faction() -> AlifeClearSkySimFaction {
    AlifeClearSkySimFaction {
      base: AlifeSmartZone {
        base: AlifeObjectSpaceRestrictor {
          base: AlifeObjectAbstract {
            game_vertex_id: u16::MAX,
            distance: 0.0,
            direct_control: 1,
            level_vertex_id: u32::MAX,
            flags: 62,
            custom_data: String::from("[faction]\r\nname = killer"),
            story_id: u32::MAX,
            spawn_story_id: u32::MAX,
          },
          shape: vec![Shape::Sphere(Sphere {
            center: Vector3d::new(0.0, 0.0, 0.0),
            radius: 1.0,
          })],
          restrictor_type: 3,
        },
      },
      community_player: 0,
      start_position_filled: 0,
      current_expansion_level: 0,
    }
  }

  // The faction's own fields: three bytes, the `nil` time, four empty tables and the marker counting them.
  #[test]
  fn writes_the_tail_closed_by_its_marker() -> XrfResult {
    let original: AlifeClearSkySimFaction = new_faction();
    let mut writer: ChunkWriter = ChunkWriter::new();

    original.write(&mut writer, &mut ChunkWriter::new(), SpawnLayout::CLEAR_SKY)?;

    assert_eq!(
      writer.buffer[writer.buffer.len() - 11..],
      [0, 0, 0, 255, 0, 0, 0, 0, 0, 9, 0]
    );
    assert_eq!(
      original.read_back(SpawnLayout::CLEAR_SKY)?,
      (writer.buffer.len(), 0, original)
    );

    Ok(())
  }

  // A faction that last spawned at some time would carry it in a form that is not read.
  #[test]
  fn refuses_a_last_spawn_time() -> XrfResult {
    let mut writer: ChunkWriter = ChunkWriter::new();

    new_faction().write(&mut writer, &mut ChunkWriter::new(), SpawnLayout::CLEAR_SKY)?;

    let time_at: usize = writer.buffer.len() - 8;

    writer.buffer[time_at] = 0;

    let error: String = AlifeClearSkySimFaction::read(
      &mut ChunkReader::<InMemoryChunkDataSource>::from_bytes(&writer.buffer)?,
      &mut ChunkFieldReplay::new(&mut ZeroedUpdateFields),
      SpawnLayout::CLEAR_SKY,
    )
    .expect_err("a zero time")
    .to_string();

    assert!(error.contains("se_sim_faction holds last spawn time 0"), "{error}");

    Ok(())
  }

  #[test]
  fn test_import_export() -> XrfResult {
    let mut original: AlifeClearSkySimFaction = new_faction();
    let mut ltx: Ltx = Ltx::new();

    original.current_expansion_level = 3;
    original.export("data", &mut ltx, SpawnLayout::CLEAR_SKY)?;

    assert_eq!(
      AlifeClearSkySimFaction::import("data", &ltx, SpawnLayout::CLEAR_SKY)?,
      original
    );

    Ok(())
  }
}
