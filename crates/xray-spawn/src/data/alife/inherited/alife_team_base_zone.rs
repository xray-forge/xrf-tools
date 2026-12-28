use serde::{Deserialize, Serialize};
use xray_chunk::{ChunkFieldReader, ChunkFieldWriter};
use xrf_error::{XrfError, XrfResult};
use xrf_ltx::{LtxRead, LtxSectionRead, LtxSectionWrite, LtxWrite};

use crate::data::alife::inherited::alife_object_space_restrictor::AlifeObjectSpaceRestrictor;
use crate::data::alife::packet::alife_packets_read_write::AlifePacketsReadWrite;
use crate::data::alife::packet::spawn_layout::SpawnLayout;

/// A multiplayer team's base, `CSE_ALifeTeamBaseZone` (`zone_team_base`, class `Z_TEAMBS`): a space restrictor with the
/// team that respawns and scores there.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AlifeTeamBaseZone {
  pub base: AlifeObjectSpaceRestrictor,
  /// Team, `m_team`; the Level Editor offers 0 to 16.
  pub team: u8,
}

impl AlifePacketsReadWrite for AlifeTeamBaseZone {
  /// Reads the restrictor, then the team (`CSE_ALifeTeamBaseZone::STATE_Read`).
  fn read<S: ChunkFieldReader, U: ChunkFieldReader>(
    spawn: &mut S,
    update: &mut U,
    layout: SpawnLayout,
  ) -> XrfResult<Self> {
    Ok(Self {
      base: AlifeObjectSpaceRestrictor::read(spawn, update, layout)?,
      team: spawn.read_u8()?,
    })
  }

  /// Writes the restrictor, then the team (`CSE_ALifeTeamBaseZone::STATE_Write`).
  fn write<S: ChunkFieldWriter, U: ChunkFieldWriter>(
    &self,
    spawn: &mut S,
    update: &mut U,
    layout: SpawnLayout,
  ) -> XrfResult {
    self.base.write(spawn, update, layout)?;
    spawn.write_u8(self.team)?;

    Ok(())
  }

  /// Imports the zone from its LTX section.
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
      team: section.read_field("team_base_zone.team")?,
    })
  }

  /// Exports the zone into its LTX section.
  fn export(&self, section_name: &str, ltx: &mut impl LtxWrite, layout: SpawnLayout) -> XrfResult {
    self.base.export(section_name, ltx, layout)?;

    ltx.with_section(section_name).set("team_base_zone.team", self.team);

    Ok(())
  }
}

#[cfg(test)]
mod tests {
  use xray_chunk::ChunkWriter;
  use xrf_error::XrfResult;
  use xrf_ltx::Ltx;
  use xrf_math::{Affine3d, Vector3d};
  use xrf_testing::GeneratedResources;

  use crate::data::alife::inherited::alife_object_abstract::AlifeObjectAbstract;
  use crate::data::alife::inherited::alife_object_space_restrictor::AlifeObjectSpaceRestrictor;
  use crate::data::alife::inherited::alife_team_base_zone::AlifeTeamBaseZone;
  use crate::data::alife::packet::alife_packets_read_write::AlifePacketsReadWrite;
  use crate::data::alife::packet::spawn_layout::SpawnLayout;
  use crate::data::generic::shape::Shape;
  use crate::data::graph::game_vertex_id::GameVertexId;

  fn team_base(team: u8) -> AlifeTeamBaseZone {
    AlifeTeamBaseZone {
      base: AlifeObjectSpaceRestrictor {
        base: AlifeObjectAbstract {
          game_vertex_id: GameVertexId::NONE,
          distance: 0.0,
          direct_control: 1,
          level_vertex_id: 4294967295,
          flags: 0,
          custom_data: String::new(),
          story_id: 4294967295,
          spawn_story_id: 4294967295,
        },
        shape: vec![Shape::Box(Affine3d {
          x_axis: Vector3d::new(5.0, 0.0, 0.0),
          y_axis: Vector3d::new(0.0, 3.0, 0.0),
          z_axis: Vector3d::new(0.0, 0.0, 5.0),
          translation: Vector3d::new(0.0, 1.5, 0.0),
        })],
        restrictor_type: 3,
      },
      team,
    }
  }

  #[test]
  fn reads_the_team_after_the_restrictor() -> XrfResult {
    let original: AlifeTeamBaseZone = team_base(2);
    let mut writer: ChunkWriter = ChunkWriter::new();

    original.write(&mut writer, &mut ChunkWriter::new(), SpawnLayout::CALL_OF_PRIPYAT)?;

    assert_eq!(writer.buffer.last(), Some(&2), "the team closes the packet");

    assert_eq!(
      original.read_back(SpawnLayout::CALL_OF_PRIPYAT)?,
      (writer.buffer.len(), 0, original)
    );

    Ok(())
  }

  #[test]
  fn imports_what_it_exports() -> XrfResult {
    let filename: String = GeneratedResources::sample_name(file!(), "import_export.ltx");
    let original: AlifeTeamBaseZone = team_base(1);
    let mut ltx: Ltx = Ltx::new();

    original.export("data", &mut ltx, SpawnLayout::CALL_OF_PRIPYAT)?;
    ltx.write_to(&mut GeneratedResources::overwrite(&filename)?)?;

    let source: Ltx = Ltx::read_from_path(GeneratedResources::path(&filename))?;

    assert_eq!(
      AlifeTeamBaseZone::import("data", &source, SpawnLayout::CALL_OF_PRIPYAT)?,
      original
    );

    Ok(())
  }
}
