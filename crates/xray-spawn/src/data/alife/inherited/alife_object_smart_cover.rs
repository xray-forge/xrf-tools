use serde::{Deserialize, Serialize};
use xray_chunk::{ChunkFieldReader, ChunkFieldWriter};
use xrf_error::{XrfError, XrfResult};
use xrf_ltx::{LtxRead, LtxSectionRead, LtxSectionWrite, LtxWrite};

use crate::data::alife::inherited::alife_object_dynamic::AlifeObjectDynamic;
use crate::data::alife::packet::alife_packets_read_write::AlifePacketsReadWrite;
use crate::data::alife::packet::spawn_layout::SpawnLayout;
use crate::data::generic::shape::Shape;

/// A smart cover, `CSE_SmartCover`. Packets below spawn version 128 have no `can_fire`, so the engine copies the combat
/// cover flag into it.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AlifeObjectSmartCover {
  pub base: AlifeObjectDynamic,
  pub shape: Vec<Shape>,
  pub description: String,
  pub hold_position_time: f32,
  pub enter_min_enemy_distance: f32,
  pub exit_min_enemy_distance: f32,
  pub is_combat_cover: u8,
  pub can_fire: u8,
}

impl AlifeObjectSmartCover {
  /// Refuses a `can_fire` the layout cannot store, unless it equals the combat cover flag.
  fn ensure_fire_flag_fits(&self, layout: SpawnLayout) -> XrfResult {
    if layout.has_smart_cover_fire_flag() {
      return Ok(());
    }

    layout.ensure_absent_default("can_fire", &self.can_fire, &self.is_combat_cover)
  }
}

impl AlifePacketsReadWrite for AlifeObjectSmartCover {
  fn read<S: ChunkFieldReader, U: ChunkFieldReader>(
    spawn: &mut S,
    update: &mut U,
    layout: SpawnLayout,
  ) -> XrfResult<Self> {
    let base: AlifeObjectDynamic = AlifeObjectDynamic::read(spawn, update, layout)?;
    let shape: Vec<Shape> = spawn.read_xr_list::<Shape>()?;
    let description: String = spawn.read_w1251_string()?;
    let hold_position_time: f32 = spawn.read_f32()?;
    let enter_min_enemy_distance: f32 = spawn.read_f32()?;
    let exit_min_enemy_distance: f32 = spawn.read_f32()?;
    let is_combat_cover: u8 = spawn.read_u8()?;
    let can_fire: u8 = if layout.has_smart_cover_fire_flag() {
      spawn.read_u8()?
    } else {
      is_combat_cover
    };

    Ok(Self {
      base,
      shape,
      description,
      hold_position_time,
      enter_min_enemy_distance,
      exit_min_enemy_distance,
      is_combat_cover,
      can_fire,
    })
  }

  fn write<S: ChunkFieldWriter, U: ChunkFieldWriter>(
    &self,
    spawn: &mut S,
    update: &mut U,
    layout: SpawnLayout,
  ) -> XrfResult {
    self.ensure_fire_flag_fits(layout)?;

    self.base.write(spawn, update, layout)?;
    spawn.write_xr_list::<Shape>(&self.shape)?;
    spawn.write_w1251_string(&self.description)?;
    spawn.write_f32(self.hold_position_time)?;
    spawn.write_f32(self.enter_min_enemy_distance)?;
    spawn.write_f32(self.exit_min_enemy_distance)?;
    spawn.write_u8(self.is_combat_cover)?;

    if layout.has_smart_cover_fire_flag() {
      spawn.write_u8(self.can_fire)?;
    }

    Ok(())
  }

  fn import<L: LtxRead>(section_name: &str, ltx: &L, layout: SpawnLayout) -> XrfResult<Self> {
    let section: &L::Section = ltx.section(section_name).ok_or_else(|| {
      XrfError::invalid(format!(
        "ALife object '{}' should be defined in ltx file ({})",
        section_name,
        file!()
      ))
    })?;

    let is_combat_cover: u8 = section.read_field("is_combat_cover")?;

    Ok(Self {
      base: AlifeObjectDynamic::import(section_name, ltx, layout)?,
      shape: Shape::import_list(section)?,
      description: section.read_field("description")?,
      hold_position_time: section.read_field("hold_position_time")?,
      enter_min_enemy_distance: section.read_field("enter_min_enemy_distance")?,
      exit_min_enemy_distance: section.read_field("exit_min_enemy_distance")?,
      is_combat_cover,
      can_fire: if layout.has_smart_cover_fire_flag() {
        section.read_field("can_fire")?
      } else {
        is_combat_cover
      },
    })
  }

  fn export(&self, section_name: &str, ltx: &mut impl LtxWrite, layout: SpawnLayout) -> XrfResult {
    self.ensure_fire_flag_fits(layout)?;
    self.base.export(section_name, ltx, layout)?;

    ltx
      .with_section(section_name)
      .set("description", &self.description)
      .set("hold_position_time", self.hold_position_time)
      .set("enter_min_enemy_distance", self.enter_min_enemy_distance)
      .set("exit_min_enemy_distance", self.exit_min_enemy_distance)
      .set("exit_min_enemy_distance", self.exit_min_enemy_distance)
      .set("is_combat_cover", self.is_combat_cover);

    if layout.has_smart_cover_fire_flag() {
      ltx.with_section(section_name).set("can_fire", self.can_fire);
    }

    Shape::export_list(&self.shape, section_name, ltx);

    Ok(())
  }
}

#[cfg(test)]
mod tests {
  use xray_chunk::ChunkWriter;
  use xrf_error::XrfResult;
  use xrf_ltx::Ltx;
  use xrf_math::{Affine3d, Sphere, Vector3d};

  use crate::data::alife::inherited::alife_object_abstract::AlifeObjectAbstract;
  use crate::data::alife::inherited::alife_object_dynamic::AlifeObjectDynamic;
  use crate::data::alife::inherited::alife_object_smart_cover::AlifeObjectSmartCover;
  use crate::data::alife::packet::alife_packets_read_write::AlifePacketsReadWrite;
  use crate::data::alife::packet::spawn_layout::SpawnLayout;
  use crate::data::generic::shape::Shape;
  use crate::data::graph::game_vertex_id::GameVertexId;

  fn new_smart_cover() -> AlifeObjectSmartCover {
    AlifeObjectSmartCover {
      base: AlifeObjectDynamic {
        base: AlifeObjectAbstract {
          game_vertex_id: GameVertexId(1001),
          distance: 65.25,
          direct_control: 412421,
          level_vertex_id: 66231,
          flags: 33,
          custom_data: String::from("custom_data"),
          story_id: 400,
          spawn_story_id: 32,
        },
      },
      shape: vec![
        Shape::Sphere(Sphere {
          center: Vector3d::new(0.5, 0.3, -0.125),
          radius: 2.5,
        }),
        Shape::Box(Affine3d {
          x_axis: Vector3d::new(1.1, 1.1, 3.1),
          y_axis: Vector3d::new(1.4, 2.2, 3.3),
          z_axis: Vector3d::new(4.0, 3.0, 5.4),
          translation: Vector3d::new(9.2, 8.3, 2.0),
        }),
      ],
      description: String::from("test-description"),
      hold_position_time: 4.532,
      enter_min_enemy_distance: 32.4,
      exit_min_enemy_distance: 25.3,
      is_combat_cover: 1,
      can_fire: 1,
    }
  }

  fn layout(version: u16) -> SpawnLayout {
    SpawnLayout {
      version,
      script_version: 8,
    }
  }

  #[test]
  fn writes_can_fire_from_version_128_only() -> XrfResult {
    let cover: AlifeObjectSmartCover = new_smart_cover();
    let (with_fire, _, read_with) = cover.read_back(layout(128))?;
    let (without_fire, _, read_without) = cover.read_back(layout(127))?;

    assert_eq!(with_fire, 136);
    assert_eq!(without_fire, with_fire - 1);
    assert_eq!(read_with, cover);
    assert_eq!(read_without, cover);

    Ok(())
  }

  // Below version 128 the engine copies the combat cover flag into `can_fire`.
  #[test]
  fn reads_can_fire_as_the_combat_cover_flag_below_version_128() -> XrfResult {
    let cover: AlifeObjectSmartCover = AlifeObjectSmartCover {
      is_combat_cover: 0,
      can_fire: 0,
      ..new_smart_cover()
    };

    assert_eq!(cover.read_back(layout(124))?.2.can_fire, 0);

    Ok(())
  }

  #[test]
  fn refuses_to_drop_a_can_fire_below_version_128() {
    let cover: AlifeObjectSmartCover = AlifeObjectSmartCover {
      is_combat_cover: 1,
      can_fire: 0,
      ..new_smart_cover()
    };
    let expected: &str = "Invalid error: Field 'can_fire' holds 0, which spawn version 124 and script version 8 have no \
                          place for: the engine reads 1 there";

    assert_eq!(
      cover
        .write(&mut ChunkWriter::new(), &mut ChunkWriter::new(), layout(124))
        .expect_err("a can_fire the packet cannot hold")
        .to_string(),
      expected
    );
    assert_eq!(
      cover
        .export("data", &mut Ltx::new(), layout(124))
        .expect_err("a can_fire the text cannot hold")
        .to_string(),
      expected
    );
  }

  // Version 122, the lowest accepted, already stores the combat cover flag.
  #[test]
  fn reads_and_writes_the_combat_cover_flag_at_version_122() -> XrfResult {
    let cover: AlifeObjectSmartCover = new_smart_cover();

    assert_eq!(cover.read_back(layout(122))?, (135, 0, cover));

    Ok(())
  }

  #[test]
  fn exports_and_imports_without_can_fire_below_version_128() -> XrfResult {
    let cover: AlifeObjectSmartCover = new_smart_cover();
    let mut ltx: Ltx = Ltx::new();

    cover.export("data", &mut ltx, layout(124))?;

    assert_eq!(ltx.get_from("data", "can_fire"), None);
    assert_eq!(AlifeObjectSmartCover::import("data", &ltx, layout(124))?, cover);

    let mut ltx: Ltx = Ltx::new();

    cover.export("data", &mut ltx, layout(128))?;

    assert_eq!(ltx.get_from("data", "can_fire"), Some("1"));
    assert_eq!(AlifeObjectSmartCover::import("data", &ltx, layout(128))?, cover);

    Ok(())
  }
}
