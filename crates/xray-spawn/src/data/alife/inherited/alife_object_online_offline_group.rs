use serde::{Deserialize, Serialize};
use xray_chunk::{ChunkFieldReader, ChunkFieldWriter};
use xrf_error::{XrfError, XrfResult};
use xrf_ltx::{LtxRead, LtxSectionRead, LtxSectionWrite, LtxWrite};
use xrf_text::{vector_from_string, vector_to_string};

#[cfg(any(test, feature = "mocks"))]
use crate::data::alife::inherited::alife_object_abstract::AlifeObjectAbstract;
use crate::data::alife::inherited::alife_object_dynamic::AlifeObjectDynamic;
use crate::data::alife::packet::alife_packets_read_write::AlifePacketsReadWrite;
use crate::data::alife::packet::spawn_layout::SpawnLayout;
#[cfg(any(test, feature = "mocks"))]
use crate::data::graph::game_vertex_id::GameVertexId;

/// A squad's server object, `CSE_ALifeOnlineOfflineGroup`: the alife object, then a `u32` count of members and their
/// object ids. The update packet is empty.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AlifeObjectOnlineOfflineGroup {
  pub base: AlifeObjectDynamic,
  /// Object ids of the members, `m_members`, assigned by the game on creation.
  pub members: Vec<u16>,
}

impl AlifePacketsReadWrite for AlifeObjectOnlineOfflineGroup {
  /// Reads the group from the chunk.
  fn read<S: ChunkFieldReader, U: ChunkFieldReader>(
    spawn: &mut S,
    update: &mut U,
    layout: SpawnLayout,
  ) -> XrfResult<Self> {
    Ok(Self {
      base: AlifeObjectDynamic::read(spawn, update, layout)?,
      members: spawn.read_u16_vector()?,
    })
  }

  /// Writes the group into the chunk.
  fn write<S: ChunkFieldWriter, U: ChunkFieldWriter>(
    &self,
    spawn: &mut S,
    update: &mut U,
    layout: SpawnLayout,
  ) -> XrfResult {
    self.base.write(spawn, update, layout)?;
    spawn.write_u16_vector(&self.members)?;

    Ok(())
  }

  /// Imports the group from its LTX section.
  fn import<L: LtxRead>(section_name: &str, ltx: &L, layout: SpawnLayout) -> XrfResult<Self> {
    let section: &L::Section = ltx.section(section_name).ok_or_else(|| {
      XrfError::invalid(format!(
        "ALife object '{}' should be defined in ltx file ({})",
        section_name,
        file!()
      ))
    })?;

    Ok(Self {
      base: AlifeObjectDynamic::import(section_name, ltx, layout)?,
      members: vector_from_string(&section.read_field::<String>("online_offline_group.members")?)?,
    })
  }

  /// Exports the object into its LTX section.
  fn export(&self, section_name: &str, ltx: &mut impl LtxWrite, layout: SpawnLayout) -> XrfResult {
    self.base.export(section_name, ltx, layout)?;

    ltx
      .with_section(section_name)
      .set("online_offline_group.members", vector_to_string(&self.members));

    Ok(())
  }
}

#[cfg(any(test, feature = "mocks"))]
impl AlifeObjectOnlineOfflineGroup {
  /// Creates a group of `members` at a fixed vertex.
  pub fn new_mock(members: Vec<u16>) -> Self {
    Self {
      base: AlifeObjectDynamic {
        base: AlifeObjectAbstract {
          game_vertex_id: GameVertexId(621),
          distance: 0.0,
          direct_control: 1,
          level_vertex_id: 52235,
          flags: 0xffff_ffbf,
          custom_data: String::new(),
          story_id: AlifeObjectAbstract::INVALID_STORY_ID,
          spawn_story_id: AlifeObjectAbstract::INVALID_STORY_ID,
        },
      },
      members,
    }
  }
}

#[cfg(test)]
mod tests {
  use xrf_error::{MapXrfErr, XrfResult};
  use xrf_ltx::Ltx;

  use crate::data::alife::inherited::alife_object_online_offline_group::AlifeObjectOnlineOfflineGroup;
  use crate::data::alife::packet::alife_packets_read_write::AlifePacketsReadWrite;
  use crate::data::alife::packet::spawn_layout::SpawnLayout;

  // The alife object's 27 bytes, the count, then two bytes per member.
  #[test]
  fn test_read_write() -> XrfResult {
    let original: AlifeObjectOnlineOfflineGroup = AlifeObjectOnlineOfflineGroup::new_mock(vec![6511, 6523]);
    assert_eq!(
      original.read_back(SpawnLayout::CALL_OF_PRIPYAT)?,
      (27 + 4 + 4, 0, original)
    );
    Ok(())
  }

  #[test]
  fn test_import_export() -> XrfResult {
    for members in [vec![], vec![6511, 6523]] {
      let original: AlifeObjectOnlineOfflineGroup = AlifeObjectOnlineOfflineGroup::new_mock(members);
      let mut ltx: Ltx = Ltx::new();

      original.export("data", &mut ltx, SpawnLayout::CALL_OF_PRIPYAT)?;

      assert_eq!(
        AlifeObjectOnlineOfflineGroup::import("data", &ltx, SpawnLayout::CALL_OF_PRIPYAT)?,
        original
      );
    }

    Ok(())
  }

  #[test]
  fn test_serialize_deserialize() -> XrfResult {
    let original: AlifeObjectOnlineOfflineGroup = AlifeObjectOnlineOfflineGroup::new_mock(vec![6511]);

    assert_eq!(
      serde_json::from_str::<AlifeObjectOnlineOfflineGroup>(&serde_json::to_string(&original).map_serialization_err()?)
        .map_serialization_err()?,
      original
    );

    Ok(())
  }
}
