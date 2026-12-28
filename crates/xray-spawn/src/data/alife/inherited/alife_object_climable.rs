use serde::{Deserialize, Serialize};
use xray_chunk::{ChunkFieldReader, ChunkFieldWriter};
use xrf_error::{XrfError, XrfResult};
use xrf_ltx::{LtxImportExport, LtxRead, LtxSectionRead, LtxSectionWrite, LtxWrite};

use crate::data::alife::inherited::alife_object_shape::AlifeObjectShape;
use crate::data::alife::packet::alife_packets_read_write::AlifePacketsReadWrite;
use crate::data::alife::packet::spawn_layout::SpawnLayout;

/// A climbable object, `CSE_ALifeObjectClimable`. Packets up to spawn version 126 store no game material, so it takes
/// the constructor's `materials\fake_ladders`.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AlifeObjectClimable {
  pub base: AlifeObjectShape,
  pub game_material: String,
}

impl AlifeObjectClimable {
  /// Game material of an object whose packet stores none.
  pub(crate) const DEFAULT_GAME_MATERIAL: &'static str = "materials\\fake_ladders";

  /// Creates a climbable object over `base` with the constructor's game material.
  fn new_default_material(base: AlifeObjectShape) -> Self {
    Self {
      base,
      game_material: String::from(Self::DEFAULT_GAME_MATERIAL),
    }
  }

  /// Refuses a game material the layout cannot store, unless it is the constructor's.
  fn ensure_material_fits(&self, layout: SpawnLayout) -> XrfResult {
    if layout.has_climable_material() {
      return Ok(());
    }

    layout.ensure_absent_default(
      "game_material",
      &self.game_material.as_str(),
      &Self::DEFAULT_GAME_MATERIAL,
    )
  }
}

impl AlifePacketsReadWrite for AlifeObjectClimable {
  fn read<S: ChunkFieldReader, U: ChunkFieldReader>(spawn: &mut S, _: &mut U, layout: SpawnLayout) -> XrfResult<Self> {
    let base: AlifeObjectShape = spawn.read_xr()?;

    if !layout.has_climable_material() {
      return Ok(Self::new_default_material(base));
    }

    Ok(Self {
      base,
      game_material: spawn.read_w1251_string()?,
    })
  }

  fn write<S: ChunkFieldWriter, U: ChunkFieldWriter>(
    &self,
    spawn: &mut S,
    _: &mut U,
    layout: SpawnLayout,
  ) -> XrfResult {
    self.ensure_material_fits(layout)?;
    spawn.write_xr(&self.base)?;

    if layout.has_climable_material() {
      spawn.write_w1251_string(&self.game_material)?;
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
    let base: AlifeObjectShape = AlifeObjectShape::import(section_name, ltx)?;

    if !layout.has_climable_material() {
      return Ok(Self::new_default_material(base));
    }

    Ok(Self {
      base,
      game_material: section.read_field("climbable.game_material")?,
    })
  }

  fn export(&self, section_name: &str, ltx: &mut impl LtxWrite, layout: SpawnLayout) -> XrfResult {
    self.ensure_material_fits(layout)?;
    self.base.export(section_name, ltx)?;

    if layout.has_climable_material() {
      ltx
        .with_section(section_name)
        .set("climbable.game_material", &self.game_material);
    }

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

  use crate::data::alife::inherited::alife_object_abstract::AlifeObjectAbstract;
  use crate::data::alife::inherited::alife_object_climable::AlifeObjectClimable;
  use crate::data::alife::inherited::alife_object_shape::AlifeObjectShape;
  use crate::data::alife::packet::alife_packets_read_write::AlifePacketsReadWrite;
  use crate::data::alife::packet::spawn_layout::SpawnLayout;
  use crate::data::generic::shape::Shape;
  use crate::data::graph::game_vertex_id::GameVertexId;

  fn new_climable(game_material: &str) -> AlifeObjectClimable {
    AlifeObjectClimable {
      base: AlifeObjectShape {
        base: AlifeObjectAbstract {
          game_vertex_id: GameVertexId(4223),
          distance: 723.23,
          direct_control: 0,
          level_vertex_id: 0,
          flags: 0,
          custom_data: String::from("custom-data"),
          story_id: 0,
          spawn_story_id: 0,
        },
        shape: vec![
          Shape::Sphere(Sphere {
            center: Vector3d::new(54.5, 0.5, 11.5),
            radius: 1.0,
          }),
          Shape::Box(Affine3d {
            x_axis: Vector3d::new(51.5, 2.5, 73.1),
            y_axis: Vector3d::new(55.1, 3.2, 2.3),
            z_axis: Vector3d::new(51.0, 3.0, 6.4),
            translation: Vector3d::new(59.2, 3.3, 3.0),
          }),
        ],
      },
      game_material: String::from(game_material),
    }
  }

  fn layout(version: u16) -> SpawnLayout {
    SpawnLayout {
      version,
      script_version: 8,
    }
  }

  #[test]
  fn writes_its_material_above_version_126_only() -> XrfResult {
    let climable: AlifeObjectClimable = new_climable(AlifeObjectClimable::DEFAULT_GAME_MATERIAL);
    let (with_material, _, read_with) = climable.read_back(layout(127))?;
    let (without_material, _, read_without) = climable.read_back(layout(126))?;

    assert_eq!(with_material, 128);
    assert_eq!(
      without_material,
      with_material - AlifeObjectClimable::DEFAULT_GAME_MATERIAL.len() - 1
    );
    assert_eq!(read_with, climable);
    assert_eq!(read_without, climable);

    let climable: AlifeObjectClimable = new_climable("dest-material");

    assert_eq!(climable.read_back(layout(128))?, (119, 0, climable));

    Ok(())
  }

  #[test]
  fn refuses_to_drop_its_material_up_to_version_126() {
    let climable: AlifeObjectClimable = new_climable("dest-material");
    let error: String = climable
      .write(&mut ChunkWriter::new(), &mut ChunkWriter::new(), layout(124))
      .expect_err("a material the packet cannot hold")
      .to_string();

    assert!(
      error.starts_with("Invalid error: Field 'game_material' holds"),
      "{error}"
    );
    assert!(climable.export("data", &mut Ltx::new(), layout(124)).is_err());
  }

  #[test]
  fn test_import_export() -> XrfResult {
    for (climable, version) in [
      (new_climable("dest-material"), 128),
      (new_climable(AlifeObjectClimable::DEFAULT_GAME_MATERIAL), 124),
    ] {
      let mut ltx: Ltx = Ltx::new();

      climable.export("data", &mut ltx, layout(version))?;

      assert_eq!(
        ltx.get_from("data", "climbable.game_material").is_some(),
        version == 128,
        "{version}"
      );
      assert_eq!(AlifeObjectClimable::import("data", &ltx, layout(version))?, climable);
    }

    Ok(())
  }

  #[test]
  fn test_serialize_deserialize() -> XrfResult {
    let original: AlifeObjectClimable = new_climable("dest-material");

    let mut file: File =
      GeneratedResources::overwrite(&GeneratedResources::sample_name(file!(), "serialize_deserialize.json"))?;

    file.write_all(to_string_pretty(&original).map_serialization_err()?.as_bytes())?;
    file.seek(SeekFrom::Start(0))?;

    let serialized: String = read_to_string(&mut file)?;

    assert_eq!(serialized.to_string(), serialized);

    assert_eq!(
      serde_json::from_str::<AlifeObjectClimable>(&serialized).map_serialization_err()?,
      original
    );

    Ok(())
  }
}
