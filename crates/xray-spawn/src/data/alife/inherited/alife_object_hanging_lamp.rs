use serde::{Deserialize, Serialize};
use xray_chunk::{ChunkFieldReader, ChunkFieldWriter};
use xrf_error::{XrfError, XrfResult};
use xrf_ltx::{LtxImportExport, LtxRead, LtxSectionRead, LtxSectionWrite, LtxWrite};

use crate::data::alife::inherited::alife_object_dynamic_visual::AlifeObjectDynamicVisual;
use crate::data::alife::inherited::alife_object_skeleton::AlifeObjectSkeleton;
use crate::data::alife::packet::alife_packets_read_write::AlifePacketsReadWrite;
use crate::data::alife::packet::spawn_layout::SpawnLayout;

#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AlifeObjectHangingLamp {
  pub base: AlifeObjectDynamicVisual,
  pub skeleton: AlifeObjectSkeleton,
  pub main_color: u32,
  pub main_brightness: f32,
  pub color_animator: String,
  pub main_range: f32,
  pub light_flags: u16,
  pub startup_animation: String,
  pub fixed_bones: String,
  pub health: f32,
  pub virtual_size: f32,
  pub ambient_radius: f32,
  pub ambient_power: f32,
  pub ambient_texture: String,
  pub light_texture: String,
  pub light_bone: String,
  pub spot_cone_angle: f32,
  pub glow_texture: String,
  pub glow_radius: f32,
  pub light_ambient_bone: String,
  pub volumetric_quality: f32,
  pub volumetric_intensity: f32,
  pub volumetric_distance: f32,
}

impl AlifeObjectHangingLamp {
  /// `CSE_ALifeObjectHangingLamp::flCastShadow`.
  pub const FLAG_CAST_SHADOW: u16 = 1 << 1;
  /// `flR1`: the engine spawns the lamp on R1.
  pub const FLAG_R1: u16 = 1 << 2;
  /// `flR2`: the engine spawns the lamp on R2 and later.
  pub const FLAG_R2: u16 = 1 << 3;
  /// `flTypeSpot`: the main light is a spot, not a point.
  pub const FLAG_SPOT: u16 = 1 << 4;
  /// `flPointAmbient`: a second point light at the ambient bone.
  pub const FLAG_POINT_AMBIENT: u16 = 1 << 5;
  /// `flVolumetric`.
  pub const FLAG_VOLUMETRIC: u16 = 1 << 6;

  /// Returns whether the engine spawns the lamp on R2 and later.
  pub fn is_spawned_on_r2(&self) -> bool {
    self.light_flags & Self::FLAG_R2 != 0
  }

  /// Returns whether the main light is a spot rather than a point.
  pub fn is_spot(&self) -> bool {
    self.light_flags & Self::FLAG_SPOT != 0
  }

  /// Returns whether the main light casts shadows, unless the lamp's section overrides it.
  pub fn casts_shadow(&self) -> bool {
    self.light_flags & Self::FLAG_CAST_SHADOW != 0
  }

  /// Returns whether the lamp has a second point light at the ambient bone.
  pub fn has_point_ambient(&self) -> bool {
    self.light_flags & Self::FLAG_POINT_AMBIENT != 0
  }

  /// Returns whether the main light is volumetric.
  pub fn is_volumetric(&self) -> bool {
    self.light_flags & Self::FLAG_VOLUMETRIC != 0
  }
}

impl AlifePacketsReadWrite for AlifeObjectHangingLamp {
  /// Reads the hanging lamp from the chunk.
  fn read<S: ChunkFieldReader, U: ChunkFieldReader>(
    spawn: &mut S,
    update: &mut U,
    layout: SpawnLayout,
  ) -> XrfResult<Self> {
    Ok(Self {
      base: AlifeObjectDynamicVisual::read(spawn, update, layout)?,
      skeleton: spawn.read_xr()?,
      main_color: spawn.read_u32()?,
      main_brightness: spawn.read_f32()?,
      color_animator: spawn.read_w1251_string()?,
      main_range: spawn.read_f32()?,
      light_flags: spawn.read_u16()?,
      startup_animation: spawn.read_w1251_string()?,
      fixed_bones: spawn.read_w1251_string()?,
      health: spawn.read_f32()?,
      virtual_size: spawn.read_f32()?,
      ambient_radius: spawn.read_f32()?,
      ambient_power: spawn.read_f32()?,
      ambient_texture: spawn.read_w1251_string()?,
      light_texture: spawn.read_w1251_string()?,
      light_bone: spawn.read_w1251_string()?,
      spot_cone_angle: spawn.read_f32()?,
      glow_texture: spawn.read_w1251_string()?,
      glow_radius: spawn.read_f32()?,
      light_ambient_bone: spawn.read_w1251_string()?,
      volumetric_quality: spawn.read_f32()?,
      volumetric_intensity: spawn.read_f32()?,
      volumetric_distance: spawn.read_f32()?,
    })
  }

  /// Writes the hanging lamp into the chunk.
  fn write<S: ChunkFieldWriter, U: ChunkFieldWriter>(
    &self,
    spawn: &mut S,
    update: &mut U,
    layout: SpawnLayout,
  ) -> XrfResult {
    self.base.write(spawn, update, layout)?;
    spawn.write_xr(&self.skeleton)?;

    spawn.write_u32(self.main_color)?;
    spawn.write_f32(self.main_brightness)?;
    spawn.write_w1251_string(&self.color_animator)?;
    spawn.write_f32(self.main_range)?;
    spawn.write_u16(self.light_flags)?;
    spawn.write_w1251_string(&self.startup_animation)?;
    spawn.write_w1251_string(&self.fixed_bones)?;
    spawn.write_f32(self.health)?;

    spawn.write_f32(self.virtual_size)?;
    spawn.write_f32(self.ambient_radius)?;
    spawn.write_f32(self.ambient_power)?;
    spawn.write_w1251_string(&self.ambient_texture)?;
    spawn.write_w1251_string(&self.light_texture)?;
    spawn.write_w1251_string(&self.light_bone)?;
    spawn.write_f32(self.spot_cone_angle)?;
    spawn.write_w1251_string(&self.glow_texture)?;
    spawn.write_f32(self.glow_radius)?;

    spawn.write_w1251_string(&self.light_ambient_bone)?;
    spawn.write_f32(self.volumetric_quality)?;
    spawn.write_f32(self.volumetric_intensity)?;
    spawn.write_f32(self.volumetric_distance)?;

    Ok(())
  }

  /// Imports the hanging lamp from its LTX section.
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
      main_color: section.read_field("hanging_lamp.main_color")?,
      main_brightness: section.read_field("hanging_lamp.main_brightness")?,
      color_animator: section.read_field("hanging_lamp.color_animator")?,
      main_range: section.read_field("hanging_lamp.main_range")?,
      light_flags: section.read_field("hanging_lamp.light_flags")?,
      startup_animation: section.read_field("hanging_lamp.startup_animation")?,
      fixed_bones: section.read_field("hanging_lamp.fixed_bones")?,
      health: section.read_field("hanging_lamp.health")?,
      virtual_size: section.read_field("hanging_lamp.virtual_size")?,
      ambient_radius: section.read_field("hanging_lamp.ambient_radius")?,
      ambient_power: section.read_field("hanging_lamp.ambient_power")?,
      ambient_texture: section.read_field("hanging_lamp.ambient_texture")?,
      light_texture: section.read_field("hanging_lamp.light_texture")?,
      light_bone: section.read_field("hanging_lamp.light_bone")?,
      spot_cone_angle: section.read_field("hanging_lamp.spot_cone_angle")?,
      glow_texture: section.read_field("hanging_lamp.glow_texture")?,
      glow_radius: section.read_field("hanging_lamp.glow_radius")?,
      light_ambient_bone: section.read_field("hanging_lamp.light_ambient_bone")?,
      volumetric_quality: section.read_field("hanging_lamp.volumetric_quality")?,
      volumetric_intensity: section.read_field("hanging_lamp.volumetric_intensity")?,
      volumetric_distance: section.read_field("hanging_lamp.volumetric_distance")?,
    })
  }

  /// Exports the object into its LTX section.
  fn export(&self, section_name: &str, ltx: &mut impl LtxWrite, layout: SpawnLayout) -> XrfResult {
    self.base.export(section_name, ltx, layout)?;
    self.skeleton.export(section_name, ltx)?;

    ltx
      .with_section(section_name)
      .set("hanging_lamp.main_color", self.main_color)
      .set("hanging_lamp.main_brightness", self.main_brightness)
      .set("hanging_lamp.color_animator", &self.color_animator)
      .set("hanging_lamp.main_range", self.main_range)
      .set("hanging_lamp.light_flags", self.light_flags)
      .set("hanging_lamp.startup_animation", &self.startup_animation)
      .set("hanging_lamp.fixed_bones", &self.fixed_bones)
      .set("hanging_lamp.health", self.health)
      .set("hanging_lamp.virtual_size", self.virtual_size)
      .set("hanging_lamp.ambient_radius", self.ambient_radius)
      .set("hanging_lamp.ambient_power", self.ambient_power)
      .set("hanging_lamp.ambient_texture", &self.ambient_texture)
      .set("hanging_lamp.light_texture", &self.light_texture)
      .set("hanging_lamp.light_bone", &self.light_bone)
      .set("hanging_lamp.spot_cone_angle", self.spot_cone_angle)
      .set("hanging_lamp.glow_texture", &self.glow_texture)
      .set("hanging_lamp.glow_radius", self.glow_radius)
      .set("hanging_lamp.light_ambient_bone", &self.light_ambient_bone)
      .set("hanging_lamp.volumetric_quality", self.volumetric_quality)
      .set("hanging_lamp.volumetric_intensity", self.volumetric_intensity)
      .set("hanging_lamp.volumetric_distance", self.volumetric_distance);

    Ok(())
  }
}

#[cfg(test)]
mod tests {
  use std::io::{Seek, SeekFrom, Write, read_to_string};

  use serde_json::to_string_pretty;
  use xrf_error::{MapXrfErr, XrfResult};
  use xrf_fs::File;
  use xrf_ltx::Ltx;
  use xrf_testing::GeneratedResources;

  use crate::data::alife::inherited::alife_object_abstract::AlifeObjectAbstract;
  use crate::data::alife::inherited::alife_object_dynamic_visual::AlifeObjectDynamicVisual;
  use crate::data::alife::inherited::alife_object_hanging_lamp::AlifeObjectHangingLamp;
  use crate::data::alife::inherited::alife_object_skeleton::AlifeObjectSkeleton;
  use crate::data::alife::packet::alife_packets_read_write::AlifePacketsReadWrite;
  use crate::data::alife::packet::spawn_layout::SpawnLayout;
  use crate::data::graph::game_vertex_id::GameVertexId;

  #[test]
  fn test_read_write() -> XrfResult {
    let original: AlifeObjectHangingLamp = AlifeObjectHangingLamp {
      base: AlifeObjectDynamicVisual {
        base: AlifeObjectAbstract {
          game_vertex_id: GameVertexId(15),
          distance: 7634.124,
          direct_control: 253,
          level_vertex_id: 3456,
          flags: 34,
          custom_data: String::from("custom-data"),
          story_id: 6987,
          spawn_story_id: 3986,
        },
        visual_name: String::from("visual-name"),
        visual_flags: 168,
      },
      skeleton: AlifeObjectSkeleton {
        name: String::from("skeleton-name"),
        flags: 0,
        source_id: 978,
      },
      main_color: 52323,
      main_brightness: 1.0,
      color_animator: String::from("color-animator"),
      main_range: 0.5,
      light_flags: 425,
      startup_animation: String::from("setup-animation"),
      fixed_bones: String::from("fixed-bones"),
      health: 1.0,
      virtual_size: 0.7,
      ambient_radius: 24.0,
      ambient_power: 52.0,
      ambient_texture: String::from("ambient-texture"),
      light_texture: String::from("light-texture"),
      light_bone: String::from("light-bone"),
      spot_cone_angle: 5.23,
      glow_texture: String::from("glow-texture"),
      glow_radius: 15.43,
      light_ambient_bone: String::from("light-ambient-bone"),
      volumetric_quality: 1.3,
      volumetric_intensity: 2.2,
      volumetric_distance: 3.1,
    };

    assert_eq!(original.read_back(SpawnLayout::CALL_OF_PRIPYAT)?, (234, 0, original));

    Ok(())
  }

  #[test]
  fn test_import_export() -> XrfResult {
    let ltx_filename: String = GeneratedResources::sample_name(file!(), "import_export.ltx");
    let mut ltx: Ltx = Ltx::new();

    let original: AlifeObjectHangingLamp = AlifeObjectHangingLamp {
      base: AlifeObjectDynamicVisual {
        base: AlifeObjectAbstract {
          game_vertex_id: GameVertexId(1),
          distance: 52.124,
          direct_control: 354,
          level_vertex_id: 3456,
          flags: 25,
          custom_data: String::from("custom-data"),
          story_id: 345,
          spawn_story_id: 346,
        },
        visual_name: String::from("visual-name"),
        visual_flags: 156,
      },
      skeleton: AlifeObjectSkeleton {
        name: String::from("skeleton-name"),
        flags: 32,
        source_id: 346,
      },
      main_color: 364,
      main_brightness: 1.0,
      color_animator: String::from("color-animator"),
      main_range: 0.5,
      light_flags: 425,
      startup_animation: String::from("setup-animation"),
      fixed_bones: String::from("fixed-bones"),
      health: 1.0,
      virtual_size: 0.27,
      ambient_radius: 24.0,
      ambient_power: 52.0,
      ambient_texture: String::from("ambient-texture"),
      light_texture: String::from("light-texture"),
      light_bone: String::from("light-bone"),
      spot_cone_angle: 25.23,
      glow_texture: String::from("glow-texture"),
      glow_radius: 16.43,
      light_ambient_bone: String::from("light-ambient-bone"),
      volumetric_quality: 21.3,
      volumetric_intensity: 22.2,
      volumetric_distance: 23.1,
    };

    original.export("data", &mut ltx, SpawnLayout::CALL_OF_PRIPYAT)?;

    ltx.write_to(&mut GeneratedResources::overwrite(&ltx_filename)?)?;

    let source: Ltx = Ltx::read_from_path(GeneratedResources::path(&ltx_filename))?;

    assert_eq!(
      AlifeObjectHangingLamp::import("data", &source, SpawnLayout::CALL_OF_PRIPYAT)?,
      original
    );

    Ok(())
  }

  #[test]
  fn test_serialize_deserialize() -> XrfResult {
    let original: AlifeObjectHangingLamp = AlifeObjectHangingLamp {
      base: AlifeObjectDynamicVisual {
        base: AlifeObjectAbstract {
          game_vertex_id: GameVertexId(16),
          distance: 263.124,
          direct_control: 25,
          level_vertex_id: 634,
          flags: 76,
          custom_data: String::from("custom-data"),
          story_id: 6987,
          spawn_story_id: 15,
        },
        visual_name: String::from("visual-name"),
        visual_flags: 168,
      },
      skeleton: AlifeObjectSkeleton {
        name: String::from("skeleton-name"),
        flags: 25,
        source_id: 15,
      },
      main_color: 25,
      main_brightness: 1.0,
      color_animator: String::from("color-animator"),
      main_range: 0.54,
      light_flags: 52,
      startup_animation: String::from("setup-animation"),
      fixed_bones: String::from("fixed-bones"),
      health: 1.0,
      virtual_size: 0.75,
      ambient_radius: 24.0,
      ambient_power: 13.0,
      ambient_texture: String::from("ambient-texture"),
      light_texture: String::from("light-texture"),
      light_bone: String::from("light-bone"),
      spot_cone_angle: 56.23,
      glow_texture: String::from("glow-texture"),
      glow_radius: 16.43,
      light_ambient_bone: String::from("light-ambient-bone"),
      volumetric_quality: 10.3,
      volumetric_intensity: 20.2,
      volumetric_distance: 30.1,
    };

    let mut file: File =
      GeneratedResources::overwrite(&GeneratedResources::sample_name(file!(), "serialize_deserialize.json"))?;

    file.write_all(to_string_pretty(&original).map_serialization_err()?.as_bytes())?;
    file.seek(SeekFrom::Start(0))?;

    let serialized: String = read_to_string(&mut file)?;

    assert_eq!(serialized.to_string(), serialized);

    assert_eq!(
      serde_json::from_str::<AlifeObjectHangingLamp>(&serialized).map_serialization_err()?,
      original
    );

    Ok(())
  }
}
