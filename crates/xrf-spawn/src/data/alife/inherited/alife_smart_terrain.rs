use serde::{Deserialize, Serialize};
use xrf_chunk::{ChunkFieldReader, ChunkFieldWriter};
use xrf_error::{XrfError, XrfResult};
use xrf_ltx::{LtxRead, LtxSectionRead, LtxSectionWrite, LtxWrite};

use crate::data::alife::inherited::alife_smart_zone::AlifeSmartZone;
use crate::data::alife::packet::alife_packets_read_write::AlifePacketsReadWrite;
use crate::data::alife::packet::spawn_layout::SpawnLayout;
use crate::data::generic::script_save_marker::ScriptSaveMarker;

#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AlifeSmartTerrain {
  pub base: AlifeSmartZone,
  /// The script class's own fields, `se_smart_terrain` in vanilla and `SmartTerrain` in xrf-engine: list counts and
  /// presence flags, each zero in a compiled spawn because the simulation has not run.
  pub arriving_objects_count: u8,
  pub object_job_descriptors_count: u8,
  pub dead_objects_infos_count: u8,
  pub smart_terrain_actor_control: u8,
  pub respawn_point: u8,
  pub staying_objects_count: u8,
}

impl AlifeSmartTerrain {
  /// The script class the trailing fields belong to, named in a refused save marker.
  const SCRIPT_CLASS: &'static str = "se_smart_terrain";

  /// Refuse a terrain carrying simulation state, whose lists and records follow the counts and flags.
  // todo: Read and write the lists and records `SmartTerrain::STATE_Write` puts behind non-zero counts and flags.
  fn ensure_compiled_state(&self) -> XrfResult {
    for (value, what) in [
      (self.arriving_objects_count, "arriving objects"),
      (self.object_job_descriptors_count, "job descriptors"),
      (self.dead_objects_infos_count, "dead object times"),
      (self.smart_terrain_actor_control, "base control"),
      (self.respawn_point, "respawn point"),
      (self.staying_objects_count, "staying objects"),
    ] {
      if value != 0 {
        return Err(XrfError::invalid(format!(
          "Smart terrain declares {what} ({value}), a simulation state a compiled spawn does not hold"
        )));
      }
    }

    Ok(())
  }
}

impl AlifePacketsReadWrite for AlifeSmartTerrain {
  /// Read ALife smart terrain data from the chunk.
  fn read<S: ChunkFieldReader, U: ChunkFieldReader>(
    spawn: &mut S,
    update: &mut U,
    layout: SpawnLayout,
  ) -> XrfResult<Self> {
    let base: AlifeSmartZone = AlifeSmartZone::read(spawn, update, layout)?;
    let [
      arriving_objects_count,
      object_job_descriptors_count,
      dead_objects_infos_count,
      smart_terrain_actor_control,
      respawn_point,
      staying_objects_count,
    ] = ScriptSaveMarker::read_or_constructed(
      spawn,
      Self::SCRIPT_CLASS,
      || [0; 6],
      |spawn| {
        Ok([
          spawn.read_u8()?,
          spawn.read_u8()?,
          spawn.read_u8()?,
          spawn.read_u8()?,
          spawn.read_u8()?,
          spawn.read_u8()?,
        ])
      },
    )?;
    let object: Self = Self {
      base,
      arriving_objects_count,
      object_job_descriptors_count,
      dead_objects_infos_count,
      smart_terrain_actor_control,
      respawn_point,
      staying_objects_count,
    };

    object.ensure_compiled_state()?;

    Ok(object)
  }

  /// Write smart terrain data into the writer.
  fn write<S: ChunkFieldWriter, U: ChunkFieldWriter>(
    &self,
    spawn: &mut S,
    update: &mut U,
    layout: SpawnLayout,
  ) -> XrfResult {
    self.ensure_compiled_state()?;

    self.base.write(spawn, update, layout)?;

    ScriptSaveMarker::write(spawn, Self::SCRIPT_CLASS, |spawn| {
      spawn.write_u8(self.arriving_objects_count)?;
      spawn.write_u8(self.object_job_descriptors_count)?;
      spawn.write_u8(self.dead_objects_infos_count)?;
      spawn.write_u8(self.smart_terrain_actor_control)?;
      spawn.write_u8(self.respawn_point)?;
      spawn.write_u8(self.staying_objects_count)?;

      Ok(())
    })
  }

  /// Import ALife smart terrain data from ltx config section.
  fn import<L: LtxRead>(section_name: &str, ltx: &L, layout: SpawnLayout) -> XrfResult<Self> {
    let section: &L::Section = ltx.section(section_name).ok_or_else(|| {
      XrfError::invalid(format!(
        "ALife object '{}' should be defined in ltx file ({})",
        section_name,
        file!()
      ))
    })?;

    Ok(Self {
      base: AlifeSmartZone::import(section_name, ltx, layout)?,
      arriving_objects_count: section.read_field("arriving_objects_count")?,
      object_job_descriptors_count: section.read_field("object_job_descriptors_count")?,
      dead_objects_infos_count: section.read_field("dead_objects_infos_count")?,
      smart_terrain_actor_control: section.read_field("smart_terrain_actor_control")?,
      respawn_point: section.read_field("respawn_point")?,
      staying_objects_count: section.read_field("staying_objects_count")?,
    })
  }

  /// Export object data into ltx file.
  fn export(&self, section_name: &str, ltx: &mut impl LtxWrite, layout: SpawnLayout) -> XrfResult {
    self.base.export(section_name, ltx, layout)?;

    ltx
      .with_section(section_name)
      .set("arriving_objects_count", self.arriving_objects_count)
      .set("object_job_descriptors_count", self.object_job_descriptors_count)
      .set("dead_objects_infos_count", self.dead_objects_infos_count)
      .set("smart_terrain_actor_control", self.smart_terrain_actor_control)
      .set("respawn_point", self.respawn_point)
      .set("staying_objects_count", self.staying_objects_count);

    Ok(())
  }
}

#[cfg(test)]
mod tests {
  use xrf_chunk::ChunkWriter;
  use xrf_error::XrfResult;
  use xrf_math::{Affine3d, Sphere, Vector3d};

  use crate::data::alife::inherited::alife_object_abstract::AlifeObjectAbstract;
  use crate::data::alife::inherited::alife_object_space_restrictor::AlifeObjectSpaceRestrictor;
  use crate::data::alife::inherited::alife_smart_terrain::AlifeSmartTerrain;
  use crate::data::alife::inherited::alife_smart_zone::AlifeSmartZone;
  use crate::data::alife::packet::alife_packets_read_write::AlifePacketsReadWrite;
  use crate::data::alife::packet::spawn_layout::SpawnLayout;
  use crate::data::generic::shape::Shape;

  fn new_terrain() -> AlifeSmartTerrain {
    AlifeSmartTerrain {
      base: AlifeSmartZone {
        base: AlifeObjectSpaceRestrictor {
          base: AlifeObjectAbstract {
            game_vertex_id: 1002,
            distance: 65.25,
            direct_control: 31231,
            level_vertex_id: 3213,
            flags: 34,
            custom_data: String::from("custom_data"),
            story_id: 400,
            spawn_story_id: 25,
          },
          shape: vec![
            Shape::Sphere(Sphere {
              center: Vector3d::new(3.5, -2.5, 11.5),
              radius: 1.0,
            }),
            Shape::Box(Affine3d {
              x_axis: Vector3d::new(1.5, 1.1, 73.1),
              y_axis: Vector3d::new(5.1, 2.2, 3.3),
              z_axis: Vector3d::new(4.0, 6.0, 2.4),
              translation: Vector3d::new(9.2, 4.3, 3.0),
            }),
          ],
          restrictor_type: 2,
        },
      },
      arriving_objects_count: 0,
      object_job_descriptors_count: 0,
      dead_objects_infos_count: 0,
      smart_terrain_actor_control: 0,
      respawn_point: 0,
      staying_objects_count: 0,
    }
  }

  #[test]
  fn test_read_write() -> XrfResult {
    let mut writer: ChunkWriter = ChunkWriter::new();
    let original: AlifeSmartTerrain = new_terrain();

    original.write(&mut writer, &mut ChunkWriter::new(), SpawnLayout::CALL_OF_PRIPYAT)?;

    assert_eq!(writer.buffer[112..], [6, 0]);
    assert_eq!(original.read_back(SpawnLayout::CALL_OF_PRIPYAT)?, (114, 0, original));

    Ok(())
  }

  // The game would read a count with nothing behind it as the start of a list.
  #[test]
  fn refuses_to_write_simulation_state_it_cannot_carry() {
    let mut terrain: AlifeSmartTerrain = new_terrain();

    terrain.respawn_point = 1;

    let error: String = terrain
      .write(
        &mut ChunkWriter::new(),
        &mut ChunkWriter::new(),
        SpawnLayout::CALL_OF_PRIPYAT,
      )
      .expect_err("a respawn point without its records")
      .to_string();

    assert!(error.contains("declares respawn point (1)"), "{error}");
  }
}
