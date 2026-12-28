use serde::{Deserialize, Serialize};
use xray_chunk::{ChunkFieldReader, ChunkFieldWriter};
use xrf_error::{XrfError, XrfResult};
use xrf_ltx::{LtxImportExport, LtxRead, LtxSectionRead, LtxSectionWrite, LtxWrite};

use crate::data::alife::inherited::alife_object_dynamic_visual::AlifeObjectDynamicVisual;
use crate::data::alife::inherited::alife_object_skeleton::AlifeObjectSkeleton;
use crate::data::alife::packet::alife_packets_read_write::AlifePacketsReadWrite;
use crate::data::alife::packet::spawn_layout::SpawnLayout;
use crate::data::alife::packet::spawn_packet_header::SpawnPacketHeader;
use crate::data::physics::physics_closing_state::PhysicsClosingState;

#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AlifeObjectPhysic {
  pub base: AlifeObjectDynamicVisual,
  pub skeleton: AlifeObjectSkeleton,
  pub physic_type: u32,
  pub mass: f32,
  pub fixed_bones: String,
  /// Physics state of the update packet. Often uninitialised in vanilla spawns, since `CPhysicObject::net_Import` drops
  /// it for a local object and a single player game never applies it.
  pub update_state: PhysicsClosingState,
}

impl AlifePacketsReadWrite for AlifeObjectPhysic {
  /// Sets no state. The engine leaves the state's count uninitialised, and xrAI writes the zero byte for none.
  fn set_spawned_update(&mut self, _: &SpawnPacketHeader) {
    self.update_state = PhysicsClosingState::Unset;
  }

  /// Reads a physic object from both packets; the update packet ends with a [`PhysicsClosingState`].
  fn read<S: ChunkFieldReader, U: ChunkFieldReader>(
    spawn: &mut S,
    update: &mut U,
    layout: SpawnLayout,
  ) -> XrfResult<Self> {
    Ok(Self {
      base: AlifeObjectDynamicVisual::read(spawn, update, layout)?,
      skeleton: spawn.read_xr()?,
      physic_type: spawn.read_u32()?,
      mass: spawn.read_f32()?,
      fixed_bones: spawn.read_w1251_string()?,
      update_state: PhysicsClosingState::read(update)?,
    })
  }

  /// Writes a physic object into both packets.
  fn write<S: ChunkFieldWriter, U: ChunkFieldWriter>(
    &self,
    spawn: &mut S,
    update: &mut U,
    layout: SpawnLayout,
  ) -> XrfResult {
    self.base.write(spawn, update, layout)?;
    spawn.write_xr(&self.skeleton)?;
    spawn.write_u32(self.physic_type)?;
    spawn.write_f32(self.mass)?;
    spawn.write_w1251_string(&self.fixed_bones)?;

    self.update_state.write(update)
  }

  /// Imports the physic object from its LTX section.
  fn import<L: LtxRead>(section_name: &str, ltx: &L, layout: SpawnLayout) -> XrfResult<Self> {
    let section: &L::Section = ltx.section(section_name).ok_or_else(|| {
      XrfError::invalid(format!(
        "ALife object '{}' should be defined in ltx file ({})",
        section_name,
        file!()
      ))
    })?;

    Ok(Self {
      base: AlifeObjectDynamicVisual::import(section_name, ltx, layout)?,
      skeleton: AlifeObjectSkeleton::import(section_name, ltx)?,
      physic_type: section.read_field("physic_type")?,
      mass: section.read_field("mass")?,
      fixed_bones: section.read_field("fixed_bones")?,
      update_state: PhysicsClosingState::import(section, "physic.update_state")?,
    })
  }

  /// Exports the object into its LTX section.
  fn export(&self, section_name: &str, ltx: &mut impl LtxWrite, layout: SpawnLayout) -> XrfResult {
    self.base.export(section_name, ltx, layout)?;
    self.skeleton.export(section_name, ltx)?;

    ltx
      .with_section(section_name)
      .set("physic_type", self.physic_type)
      .set("mass", self.mass)
      .set("fixed_bones", &self.fixed_bones);

    self.update_state.export(section_name, "physic.update_state", ltx);

    Ok(())
  }
}

#[cfg(test)]
mod tests {
  use xray_chunk::{ChunkReader, ChunkWriter, InMemoryChunkDataSource, XrayRead};
  use xrf_error::XrfResult;
  use xrf_ltx::Ltx;
  use xrf_math::Vector3d;

  use crate::data::alife::inherited::alife_object_abstract::AlifeObjectAbstract;
  use crate::data::alife::inherited::alife_object_dynamic_visual::AlifeObjectDynamicVisual;
  use crate::data::alife::inherited::alife_object_physic::AlifeObjectPhysic;
  use crate::data::alife::inherited::alife_object_skeleton::AlifeObjectSkeleton;
  use crate::data::alife::packet::alife_packets_read_write::AlifePacketsReadWrite;
  use crate::data::alife::packet::spawn_layout::SpawnLayout;
  use crate::data::graph::game_vertex_id::GameVertexId;
  use crate::data::physics::physics_closing_state::PhysicsClosingState;
  use crate::data::physics::physics_net_state::PhysicsNetState;
  use crate::data::physics::raw_float::RawFloat;

  fn new_object() -> AlifeObjectPhysic {
    AlifeObjectPhysic {
      base: AlifeObjectDynamicVisual {
        base: AlifeObjectAbstract {
          game_vertex_id: GameVertexId(35794),
          distance: 25.23,
          direct_control: 1243,
          level_vertex_id: 34623,
          flags: 62,
          custom_data: String::from("custom-data"),
          story_id: 825679,
          spawn_story_id: 1452,
        },
        visual_name: String::from("visual-name"),
        visual_flags: 34,
      },
      skeleton: AlifeObjectSkeleton {
        name: String::from("skeleton-name"),
        flags: 0,
        source_id: 2153,
      },
      physic_type: 6,
      mass: 5.0,
      fixed_bones: String::from("fixed-bones"),
      update_state: PhysicsClosingState::Set(PhysicsNetState::new_mock(Vector3d::new(10.0, 0.5, -3.0))),
    }
  }

  #[test]
  fn test_read_write() -> XrfResult {
    let original: AlifeObjectPhysic = new_object();

    assert_eq!(original.read_back(SpawnLayout::CALL_OF_PRIPYAT)?, (88, 54, original));

    Ok(())
  }

  #[test]
  fn reads_and_writes_an_object_without_a_physics_state() -> XrfResult {
    let mut original: AlifeObjectPhysic = new_object();

    original.update_state = PhysicsClosingState::Unset;

    assert_eq!(original.read_back(SpawnLayout::CALL_OF_PRIPYAT)?, (88, 1, original));

    Ok(())
  }

  // `UPDATE_Read` returns at once on an empty packet.
  #[test]
  fn keeps_an_empty_update_packet() -> XrfResult {
    let mut original: AlifeObjectPhysic = new_object();
    let mut spawn: ChunkWriter = ChunkWriter::new();
    let mut update: ChunkWriter = ChunkWriter::new();

    original.update_state = PhysicsClosingState::Absent;
    original.write(&mut spawn, &mut update, SpawnLayout::CALL_OF_PRIPYAT)?;

    assert!(update.buffer.is_empty());

    let mut spawn_reader: ChunkReader<InMemoryChunkDataSource> = ChunkReader::from_bytes(&spawn.buffer)?;
    // Packet length and `M_UPDATE` action, already read by `AlifeObject`, with nothing after them.
    let mut update_reader: ChunkReader<InMemoryChunkDataSource> = ChunkReader::from_bytes(&[2, 0, 0, 0])?;

    update_reader.read_u32()?;

    assert_eq!(
      AlifeObjectPhysic::read(&mut spawn_reader, &mut update_reader, SpawnLayout::CALL_OF_PRIPYAT)?,
      original
    );

    Ok(())
  }

  // The SDK's 2009 factory writes a zero byte, then a state of no items with both velocities set.
  #[test]
  fn reads_a_state_the_sdk_packed_to_zero() -> XrfResult {
    let mut original: AlifeObjectPhysic = new_object();
    let mut state: PhysicsNetState = PhysicsNetState::new_mock(Vector3d::new(1.0, 2.0, 3.0));

    state.item_count = 0;
    state.enabled = false;
    state.angular_velocity = Some([0.5, 0.0, 0.0].map(RawFloat::from));
    state.linear_velocity = Some([0.0, -1.0, 0.0].map(RawFloat::from));
    original.update_state = PhysicsClosingState::Set(state);

    assert_eq!(
      original.read_back(SpawnLayout::CALL_OF_PRIPYAT)?,
      (88, 1 + 36 + 16 + 24 + 1, original)
    );

    Ok(())
  }

  #[test]
  fn test_import_export() -> XrfResult {
    for update_state in [
      new_object().update_state,
      PhysicsClosingState::Unset,
      PhysicsClosingState::Absent,
    ] {
      let original: AlifeObjectPhysic = AlifeObjectPhysic {
        update_state,
        ..new_object()
      };
      let mut ltx: Ltx = Ltx::new();

      original.export("data", &mut ltx, SpawnLayout::CALL_OF_PRIPYAT)?;

      assert_eq!(
        AlifeObjectPhysic::import("data", &ltx, SpawnLayout::CALL_OF_PRIPYAT)?,
        original
      );
    }

    Ok(())
  }
}
