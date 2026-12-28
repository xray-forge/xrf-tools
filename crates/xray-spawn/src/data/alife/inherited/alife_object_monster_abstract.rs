use serde::{Deserialize, Serialize};
use xray_chunk::{ChunkFieldReader, ChunkFieldWriter};
use xrf_error::{XrfError, XrfResult};
use xrf_ltx::{LtxRead, LtxSectionRead, LtxSectionWrite, LtxWrite};
use xrf_math::Vector3d;

use crate::data::alife::inherited::alife_object_creature::AlifeObjectCreature;
use crate::data::alife::packet::alife_packets_read_write::AlifePacketsReadWrite;
use crate::data::alife::packet::spawn_layout::SpawnLayout;
use crate::data::alife::packet::spawn_packet_header::SpawnPacketHeader;
use crate::data::graph::game_vertex_id::GameVertexId;

/// A creature the alife simulation moves offline, `CSE_ALifeMonsterAbstract`: every monster and stalker.
///
/// After the creature's fields, the spawn packet adds space restrictions and the smart terrain, and the update packet
/// adds the game graph edge being walked.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AlifeObjectMonsterAbstract {
  pub base: AlifeObjectCreature,
  /// Restrictors the creature may not leave, `m_out_space_restrictors`, as a comma-separated list of names.
  pub out_space_restrictors: String,
  /// Restrictors the creature may not enter, `m_in_space_restrictors`.
  pub in_space_restrictors: String,
  /// Smart terrain of the creature's job, `m_smart_terrain_id`; `u16::MAX` for none.
  pub smart_terrain_id: u16,
  /// Whether the creature reached its smart terrain task, a C++ `bool` stored as one byte.
  pub task_reached: u8,
  /// Game vertex being walked to, `m_tNextGraphID`.
  pub update_next_game_vertex_id: GameVertexId,
  /// Game vertex being walked from, `m_tPrevGraphID`.
  pub update_previous_game_vertex_id: GameVertexId,
  pub update_distance_from_point: f32,
  pub update_distance_to_point: f32,
}

impl AlifeObjectMonsterAbstract {
  /// Moves the creature to `position`, facing `direction`.
  pub fn move_to(&mut self, position: &Vector3d, direction: &Vector3d) {
    self.base.move_to(position, direction);
  }
}

impl AlifeObjectMonsterAbstract {
  /// Reads `m_task_reached`: a raw `bool` in bytes, a `u16` of 0 or 1 in the field form
  /// (`CSE_ALifeMonsterAbstract::STATE_Read`).
  fn read_task_reached<R: ChunkFieldReader>(reader: &mut R) -> XrfResult<u8> {
    if reader.is_field_form() {
      Ok(u8::from(reader.read_u16()? != 0))
    } else {
      reader.read_u8()
    }
  }

  /// Writes `m_task_reached` (`CSE_ALifeMonsterAbstract::STATE_Write`).
  fn write_task_reached<W: ChunkFieldWriter>(&self, writer: &mut W) -> XrfResult {
    if writer.is_field_form() {
      writer.write_u16(u16::from(self.task_reached != 0))
    } else {
      writer.write_u8(self.task_reached)
    }
  }
}

impl AlifePacketsReadWrite for AlifeObjectMonsterAbstract {
  /// Sets the creature's fields and an unset graph edge with no distance. The constructor copies the edge from the
  /// object's game vertex before that is read.
  fn set_spawned_update(&mut self, header: &SpawnPacketHeader) {
    self.base.set_spawned_update(header);
    self.update_next_game_vertex_id = GameVertexId::NONE;
    self.update_previous_game_vertex_id = GameVertexId::NONE;
    self.update_distance_from_point = 0.0;
    self.update_distance_to_point = 0.0;
  }

  /// Reads the monster from both packets.
  fn read<S: ChunkFieldReader, U: ChunkFieldReader>(
    spawn: &mut S,
    update: &mut U,
    layout: SpawnLayout,
  ) -> XrfResult<Self> {
    Ok(Self {
      base: AlifeObjectCreature::read(spawn, update, layout)?,
      out_space_restrictors: spawn.read_w1251_string()?,
      in_space_restrictors: spawn.read_w1251_string()?,
      smart_terrain_id: spawn.read_u16()?,
      task_reached: Self::read_task_reached(spawn)?,
      update_next_game_vertex_id: GameVertexId::of_stored(update.read_u16()?),
      update_previous_game_vertex_id: GameVertexId::of_stored(update.read_u16()?),
      update_distance_from_point: update.read_f32()?,
      update_distance_to_point: update.read_f32()?,
    })
  }

  /// Writes the monster into both packets.
  fn write<S: ChunkFieldWriter, U: ChunkFieldWriter>(
    &self,
    spawn: &mut S,
    update: &mut U,
    layout: SpawnLayout,
  ) -> XrfResult {
    self.base.write(spawn, update, layout)?;

    spawn.write_w1251_string(&self.out_space_restrictors)?;
    spawn.write_w1251_string(&self.in_space_restrictors)?;
    spawn.write_u16(self.smart_terrain_id)?;
    self.write_task_reached(spawn)?;

    update.write_u16(self.update_next_game_vertex_id.to_stored()?)?;
    update.write_u16(self.update_previous_game_vertex_id.to_stored()?)?;
    update.write_f32(self.update_distance_from_point)?;
    update.write_f32(self.update_distance_to_point)?;

    Ok(())
  }

  /// Imports the monster from its LTX section.
  fn import<L: LtxRead>(section_name: &str, ltx: &L, layout: SpawnLayout) -> XrfResult<Self> {
    let section: &L::Section = ltx.section(section_name).ok_or_else(|| {
      XrfError::invalid(format!(
        "ALife object '{}' should be defined in ltx file ({})",
        section_name,
        file!()
      ))
    })?;

    Ok(Self {
      base: AlifeObjectCreature::import(section_name, ltx, layout)?,
      out_space_restrictors: section.read_field("monster.out_space_restrictors")?,
      in_space_restrictors: section.read_field("monster.in_space_restrictors")?,
      smart_terrain_id: section.read_field("monster.smart_terrain_id")?,
      task_reached: section.read_field("monster.task_reached")?,
      update_next_game_vertex_id: GameVertexId::of_stored(section.read_field("monster.update_next_game_vertex_id")?),
      update_previous_game_vertex_id: GameVertexId::of_stored(
        section.read_field("monster.update_previous_game_vertex_id")?,
      ),
      update_distance_from_point: section.read_field("monster.update_distance_from_point")?,
      update_distance_to_point: section.read_field("monster.update_distance_to_point")?,
    })
  }

  /// Exports the object into its LTX section.
  fn export(&self, section_name: &str, ltx: &mut impl LtxWrite, layout: SpawnLayout) -> XrfResult {
    self.base.export(section_name, ltx, layout)?;

    ltx
      .with_section(section_name)
      .set("monster.out_space_restrictors", &self.out_space_restrictors)
      .set("monster.in_space_restrictors", &self.in_space_restrictors)
      .set("monster.smart_terrain_id", self.smart_terrain_id)
      .set("monster.task_reached", self.task_reached)
      .set(
        "monster.update_next_game_vertex_id",
        self.update_next_game_vertex_id.to_stored()?,
      )
      .set(
        "monster.update_previous_game_vertex_id",
        self.update_previous_game_vertex_id.to_stored()?,
      )
      .set("monster.update_distance_from_point", self.update_distance_from_point)
      .set("monster.update_distance_to_point", self.update_distance_to_point);

    Ok(())
  }
}

#[cfg(any(test, feature = "mocks"))]
impl AlifeObjectMonsterAbstract {
  /// Creates a creature at `position` as the SDK compiles one: no restrictions, no smart terrain and an unset graph
  /// edge.
  pub fn new_mock(position: Vector3d) -> Self {
    Self {
      base: AlifeObjectCreature::new_mock(position),
      out_space_restrictors: String::new(),
      in_space_restrictors: String::new(),
      smart_terrain_id: u16::MAX,
      task_reached: 0,
      update_next_game_vertex_id: GameVertexId::NONE,
      update_previous_game_vertex_id: GameVertexId::NONE,
      update_distance_from_point: 0.0,
      update_distance_to_point: 0.0,
    }
  }
}

#[cfg(test)]
mod tests {
  use xrf_error::{MapXrfErr, XrfResult};
  use xrf_ltx::Ltx;
  use xrf_math::Vector3d;

  use crate::data::alife::inherited::alife_object_monster_abstract::AlifeObjectMonsterAbstract;
  use crate::data::alife::packet::alife_packets_read_write::AlifePacketsReadWrite;
  use crate::data::alife::packet::spawn_layout::SpawnLayout;
  use crate::data::graph::game_vertex_id::GameVertexId;

  fn new_object() -> AlifeObjectMonsterAbstract {
    let mut object: AlifeObjectMonsterAbstract = AlifeObjectMonsterAbstract::new_mock(Vector3d::new(1.0, 2.0, 3.0));

    object.out_space_restrictors = String::from("zat_a2_restrictor,zat_b5_restrictor");
    object.in_space_restrictors = String::from("zat_sr_noweap");
    object.smart_terrain_id = 812;
    object.task_reached = 1;
    object.update_next_game_vertex_id = GameVertexId(44);
    object.update_previous_game_vertex_id = GameVertexId(43);
    object.update_distance_from_point = 2.5;
    object.update_distance_to_point = 10.25;

    object
  }

  // Two strings, the smart terrain and a byte after the creature's 88 spawn bytes; two vertices and two distances after
  // its 40 update bytes.
  #[test]
  fn test_read_write() -> XrfResult {
    let original: AlifeObjectMonsterAbstract = new_object();

    assert_eq!(
      original.read_back(SpawnLayout::CALL_OF_PRIPYAT)?,
      (88 + 36 + 14 + 2 + 1, 40 + 12, original)
    );

    Ok(())
  }

  #[test]
  fn test_import_export() -> XrfResult {
    let original: AlifeObjectMonsterAbstract = new_object();
    let mut ltx: Ltx = Ltx::new();

    original.export("data", &mut ltx, SpawnLayout::CALL_OF_PRIPYAT)?;

    assert_eq!(
      AlifeObjectMonsterAbstract::import("data", &ltx, SpawnLayout::CALL_OF_PRIPYAT)?,
      original
    );

    Ok(())
  }

  #[test]
  fn test_serialize_deserialize() -> XrfResult {
    let original: AlifeObjectMonsterAbstract = new_object();

    assert_eq!(
      serde_json::from_str::<AlifeObjectMonsterAbstract>(&serde_json::to_string(&original).map_serialization_err()?)
        .map_serialization_err()?,
      original
    );

    Ok(())
  }
}
