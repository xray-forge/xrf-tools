use serde::{Deserialize, Serialize};
use xray_chunk::{ChunkFieldReader, ChunkFieldWriter};
use xrf_error::{XrfError, XrfResult};
use xrf_ltx::{LtxRead, LtxSectionRead, LtxSectionWrite, LtxWrite};
use xrf_math::Vector3d;

use crate::data::alife::inherited::alife_object_space_restrictor::AlifeObjectSpaceRestrictor;
use crate::data::alife::packet::alife_packets_read_write::AlifePacketsReadWrite;
use crate::data::alife::packet::spawn_layout::SpawnLayout;
use crate::data::generic::script_save_marker::ScriptSaveMarker;
use crate::data::graph::game_vertex_id::GameVertexId;

#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AlifeLevelChanger {
  pub base: AlifeObjectSpaceRestrictor,
  pub dest_game_vertex_id: GameVertexId,
  pub dest_level_vertex_id: u32,
  pub dest_position: Vector3d<f32>,
  pub dest_direction: Vector3d<f32>,
  pub dest_level_name: String,
  pub dest_graph_point: String,
  pub silent_mode: u8,
  /// Script class fields, saved by `se_level_changer` (`LevelChanger` in xrf-engine).
  pub enabled: u8,
  pub hint: String,
}

impl AlifeLevelChanger {
  /// Script class name used in save marker errors.
  const SCRIPT_CLASS: &'static str = "se_level_changer";

  /// Hint set by the script class's constructor, along with `enabled` true.
  const CONSTRUCTED_HINT: &'static str = "level_changer_invitation";
}

impl AlifePacketsReadWrite for AlifeLevelChanger {
  /// Reads the level changer from the chunk.
  fn read<S: ChunkFieldReader, U: ChunkFieldReader>(
    spawn: &mut S,
    update: &mut U,
    layout: SpawnLayout,
  ) -> XrfResult<Self> {
    let base: AlifeObjectSpaceRestrictor = AlifeObjectSpaceRestrictor::read(spawn, update, layout)?;
    let dest_game_vertex_id: GameVertexId = GameVertexId::of_stored(spawn.read_u16()?);
    let dest_level_vertex_id: u32 = spawn.read_u32()?;
    // `STATE_Write` stores the position as three floats and the angles as one vector.
    let dest_position: Vector3d = Vector3d::new(spawn.read_f32()?, spawn.read_f32()?, spawn.read_f32()?);
    let dest_direction: Vector3d = spawn.read_xr()?;
    let dest_level_name: String = spawn.read_w1251_string()?;
    let dest_graph_point: String = spawn.read_w1251_string()?;
    let silent_mode: u8 = spawn.read_u8()?;
    let (enabled, hint): (u8, String) = ScriptSaveMarker::read_or_constructed(
      spawn,
      Self::SCRIPT_CLASS,
      || (1, String::from(Self::CONSTRUCTED_HINT)),
      |spawn| Ok((spawn.read_u8()?, spawn.read_w1251_string()?)),
    )?;

    Ok(Self {
      base,
      dest_game_vertex_id,
      dest_level_vertex_id,
      dest_position,
      dest_direction,
      dest_level_name,
      dest_graph_point,
      silent_mode,
      enabled,
      hint,
    })
  }

  /// Writes the object into the chunk.
  fn write<S: ChunkFieldWriter, U: ChunkFieldWriter>(
    &self,
    spawn: &mut S,
    update: &mut U,
    layout: SpawnLayout,
  ) -> XrfResult {
    self.base.write(spawn, update, layout)?;

    spawn.write_u16(self.dest_game_vertex_id.to_stored()?)?;
    spawn.write_u32(self.dest_level_vertex_id)?;

    // Three separate fields, as in `CSE_ALifeLevelChanger::STATE_Write`: same bytes as a vector, but not the same field
    // form.
    for component in self.dest_position.to_array() {
      spawn.write_f32(component)?;
    }

    spawn.write_xr(&self.dest_direction)?;

    spawn.write_w1251_string(&self.dest_level_name)?;
    spawn.write_w1251_string(&self.dest_graph_point)?;
    spawn.write_u8(self.silent_mode)?;

    ScriptSaveMarker::write(spawn, Self::SCRIPT_CLASS, |spawn| {
      spawn.write_u8(self.enabled)?;
      spawn.write_w1251_string(&self.hint)?;

      Ok(())
    })
  }

  /// Imports the level changer from its LTX section.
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
      dest_game_vertex_id: GameVertexId::of_stored(section.read_field("level_changer.dest_game_vertex_id")?),
      dest_level_vertex_id: section.read_field("level_changer.dest_level_vertex_id")?,
      dest_position: section.read_field("level_changer.dest_position")?,
      dest_direction: section.read_field("level_changer.dest_direction")?,
      dest_level_name: section.read_field("level_changer.dest_level_name")?,
      dest_graph_point: section.read_field("level_changer.dest_graph_point")?,
      silent_mode: section.read_field("level_changer.silent_mode")?,
      enabled: section.read_field("level_changer.enabled")?,
      hint: section.read_field("level_changer.hint")?,
    })
  }

  /// Exports the object into its LTX section.
  fn export(&self, section_name: &str, ltx: &mut impl LtxWrite, layout: SpawnLayout) -> XrfResult {
    self.base.export(section_name, ltx, layout)?;

    ltx
      .with_section(section_name)
      .set(
        "level_changer.dest_game_vertex_id",
        self.dest_game_vertex_id.to_stored()?,
      )
      .set("level_changer.dest_level_vertex_id", self.dest_level_vertex_id)
      .set("level_changer.dest_position", self.dest_position)
      .set("level_changer.dest_direction", self.dest_direction)
      .set("level_changer.dest_level_name", &self.dest_level_name)
      .set("level_changer.dest_graph_point", &self.dest_graph_point)
      .set("level_changer.silent_mode", self.silent_mode)
      .set("level_changer.enabled", self.enabled)
      .set("level_changer.hint", &self.hint);

    Ok(())
  }
}

#[cfg(test)]
mod tests {
  use std::io::{Seek, SeekFrom, Write, read_to_string};

  use serde_json::to_string_pretty;
  use xray_chunk::ChunkWriter;
  use xrf_error::{MapXrfErr, XrfResult};
  use xrf_fs::File;
  use xrf_ltx::Ltx;
  use xrf_math::{Affine3d, Sphere, Vector3d};
  use xrf_testing::GeneratedResources;

  use crate::data::alife::inherited::alife_level_changer::AlifeLevelChanger;
  use crate::data::alife::inherited::alife_object_abstract::AlifeObjectAbstract;
  use crate::data::alife::inherited::alife_object_space_restrictor::AlifeObjectSpaceRestrictor;
  use crate::data::alife::packet::alife_packets_read_write::AlifePacketsReadWrite;
  use crate::data::alife::packet::spawn_layout::SpawnLayout;
  use crate::data::generic::shape::Shape;
  use crate::data::graph::game_vertex_id::GameVertexId;

  #[test]
  fn test_read_write() -> XrfResult {
    let mut writer: ChunkWriter = ChunkWriter::new();

    let original: AlifeLevelChanger = AlifeLevelChanger {
      base: AlifeObjectSpaceRestrictor {
        base: AlifeObjectAbstract {
          game_vertex_id: GameVertexId(12451),
          distance: 253.0,
          direct_control: 12,
          level_vertex_id: 331,
          flags: 33,
          custom_data: String::from("custom-data"),
          story_id: 4553,
          spawn_story_id: 213,
        },
        shape: vec![
          Shape::Sphere(Sphere {
            center: Vector3d::new(4.5, 0.5, 11.5),
            radius: 1.0,
          }),
          Shape::Box(Affine3d {
            x_axis: Vector3d::new(1.5, 2.5, 73.1),
            y_axis: Vector3d::new(5.1, 3.2, 2.3),
            z_axis: Vector3d::new(1.0, 3.0, 6.4),
            translation: Vector3d::new(9.2, 3.3, 3.0),
          }),
        ],
        restrictor_type: 3,
      },
      dest_game_vertex_id: GameVertexId(312),
      dest_level_vertex_id: 3312,
      dest_position: Vector3d::new(4.0, 3.0, 2.0),
      dest_direction: Vector3d::new(1.0, 2.0, 3.0),
      dest_level_name: String::from("dest-level"),
      dest_graph_point: String::from("dest-graph-point"),
      silent_mode: 1,
      enabled: 1,
      hint: String::from("hint"),
    };

    original.write(&mut writer, &mut ChunkWriter::new(), SpawnLayout::CALL_OF_PRIPYAT)?;

    // The marker counts the flag and the hint with its terminator.
    assert_eq!(writer.buffer[171..], [6, 0]);
    assert_eq!(original.read_back(SpawnLayout::CALL_OF_PRIPYAT)?, (173, 0, original));

    Ok(())
  }

  #[test]
  fn test_import_export() -> XrfResult {
    let ltx_filename: String = GeneratedResources::sample_name(file!(), "import_export.ltx");
    let mut ltx: Ltx = Ltx::new();

    let original: AlifeLevelChanger = AlifeLevelChanger {
      base: AlifeObjectSpaceRestrictor {
        base: AlifeObjectAbstract {
          game_vertex_id: GameVertexId(7),
          distance: 1.0,
          direct_control: 25,
          level_vertex_id: 14,
          flags: 64,
          custom_data: String::from("custom-data"),
          story_id: 47,
          spawn_story_id: 213,
        },
        shape: vec![
          Shape::Sphere(Sphere {
            center: Vector3d::new(4.5, 0.5, 11.5),
            radius: 1.0,
          }),
          Shape::Box(Affine3d {
            x_axis: Vector3d::new(21.5, 32.5, 73.1),
            y_axis: Vector3d::new(25.1, 33.2, 42.3),
            z_axis: Vector3d::new(21.0, 33.0, 46.4),
            translation: Vector3d::new(29.2, 33.3, 43.0),
          }),
        ],
        restrictor_type: 3,
      },
      dest_game_vertex_id: GameVertexId(312),
      dest_level_vertex_id: 3312,
      dest_position: Vector3d::new(4.0, 3.0, 5.0),
      dest_direction: Vector3d::new(5.0, 2.0, 3.0),
      dest_level_name: String::from("dest-level"),
      dest_graph_point: String::from("dest-graph-point"),
      silent_mode: 1,
      enabled: 0,
      hint: String::from("hint"),
    };

    original.export("data", &mut ltx, SpawnLayout::CALL_OF_PRIPYAT)?;

    ltx.write_to(&mut GeneratedResources::overwrite(&ltx_filename)?)?;

    let source: Ltx = Ltx::read_from_path(GeneratedResources::path(&ltx_filename))?;

    assert_eq!(
      AlifeLevelChanger::import("data", &source, SpawnLayout::CALL_OF_PRIPYAT)?,
      original
    );

    Ok(())
  }

  #[test]
  fn test_serialize_deserialize() -> XrfResult {
    let original: AlifeLevelChanger = AlifeLevelChanger {
      base: AlifeObjectSpaceRestrictor {
        base: AlifeObjectAbstract {
          game_vertex_id: GameVertexId(5),
          distance: 10.0,
          direct_control: 15,
          level_vertex_id: 35,
          flags: 12,
          custom_data: String::from("custom-data"),
          story_id: 45,
          spawn_story_id: 1,
        },
        shape: vec![
          Shape::Sphere(Sphere {
            center: Vector3d::new(4.5, 0.5, 11.5),
            radius: 1.0,
          }),
          Shape::Box(Affine3d {
            x_axis: Vector3d::new(10.5, 20.5, 73.1),
            y_axis: Vector3d::new(5.1, 30.2, 2.3),
            z_axis: Vector3d::new(1.0, 3.0, 60.4),
            translation: Vector3d::new(90.2, 30.3, 3.0),
          }),
        ],
        restrictor_type: 3,
      },
      dest_game_vertex_id: GameVertexId(312),
      dest_level_vertex_id: 3312,
      dest_position: Vector3d::new(40.0, 30.0, 20.0),
      dest_direction: Vector3d::new(10.0, 20.0, 30.0),
      dest_level_name: String::from("dest-level"),
      dest_graph_point: String::from("dest-graph-point"),
      silent_mode: 0,
      enabled: 1,
      hint: String::from("hint"),
    };

    let mut file: File =
      GeneratedResources::overwrite(&GeneratedResources::sample_name(file!(), "serialize_deserialize.json"))?;

    file.write_all(to_string_pretty(&original).map_serialization_err()?.as_bytes())?;
    file.seek(SeekFrom::Start(0))?;

    let serialized: String = read_to_string(&mut file)?;

    assert_eq!(serialized.to_string(), serialized);

    assert_eq!(
      serde_json::from_str::<AlifeLevelChanger>(&serialized).map_serialization_err()?,
      original
    );

    Ok(())
  }
}
