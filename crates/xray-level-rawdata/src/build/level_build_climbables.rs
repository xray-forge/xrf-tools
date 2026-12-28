use xray_editable_level::EditableSceneObject;
use xray_editable_object::EditableObjectFile;
use xray_gamemtl::{GameMtlFile, GameMtlMaterial};
use xray_spawn::{
  AlifeObject, AlifeObjectAbstract, AlifeObjectClimable, AlifeObjectInherited, AlifeObjectShape, ClsId, GameVertexId,
  Shape, SpawnId, SpawnPacketHeader,
};
use xrf_error::XrfResult;
use xrf_math::glam::{DVec3, Vec3};
use xrf_math::{Affine3d, Vector3d};

use crate::build::level_build_climbable_export::LevelBuildClimbableExport;
use crate::build::level_build_part_box::LevelBuildPartBox;
use crate::build::level_build_part_groups::LevelBuildPartGroups;
use crate::build::level_build_parts::LevelBuildParts;
use crate::provenance::level_scene_finding::LevelSceneFinding;

/// Ladders cut out of the geometry (`ESceneObjectTool::ExportClimableObjects`).
///
/// Each part of climbable faces becomes a `climable_object` `clmbl#<n>` shaped as its box, its thinnest axis turned the
/// way its faces look, with the game material of its last face.
pub(crate) struct LevelBuildClimbables {
  parts: LevelBuildParts,
}

impl Default for LevelBuildClimbables {
  fn default() -> Self {
    Self {
      parts: LevelBuildParts::new(GameMtlMaterial::FLAG_CLIMABLE),
    }
  }
}

impl LevelBuildClimbables {
  /// Section of every ladder.
  const SECTION: &'static str = "climable_object";
  /// Name of a ladder before its number.
  const NAME_PREFIX: &'static str = "clmbl#";

  /// Adds the faces of `object` whose game material is climbable, placed by `placed`.
  ///
  /// # Errors
  ///
  /// Returns an error where [`LevelBuildParts::add_object`] does.
  pub(crate) fn add_object(
    &mut self,
    placed: &EditableSceneObject,
    object: &EditableObjectFile,
    game_materials: &GameMtlFile,
  ) -> XrfResult {
    self.parts.add_object(placed, object, game_materials)
  }

  /// Makes a ladder of each part, numbered by part.
  ///
  /// A part is refused, as the Build refuses it, when a face shares no edge with another, or when its faces do not look
  /// along its thinnest axis.
  pub(crate) fn into_export(self) -> LevelBuildClimbableExport {
    let mut export: LevelBuildClimbableExport = LevelBuildClimbableExport {
      entities: Vec::new(),
      findings: Vec::new(),
    };

    let groups: LevelBuildPartGroups = self.parts.group();

    for (index, part) in groups.parts.iter().enumerate() {
      let name: String = format!("{}{index}", Self::NAME_PREFIX);

      match self.get_entity(&groups, &name, part) {
        Ok(entity) => export.entities.push(entity),
        Err(reason) => export.findings.push(LevelSceneFinding::of_entity(name, reason)),
      }
    }

    export
  }

  /// Returns the ladder of `part`, or the reason it is refused.
  fn get_entity(&self, groups: &LevelBuildPartGroups, name: &str, part: &[usize]) -> Result<AlifeObject, String> {
    if groups
      .get_edge_neighbours(&self.parts.faces, part)
      .iter()
      .any(Vec::is_empty)
    {
      return Err(String::from(
        "a face of it shares no edge with another (\"Error face found\")",
      ));
    }

    let mut fitted: LevelBuildPartBox = self
      .parts
      .fit_box(part)
      .ok_or_else(|| String::from("its corners hold no box"))?;
    let normal: DVec3 = part
      .iter()
      .flat_map(|face| self.parts.faces[*face].normals)
      .fold(DVec3::ZERO, |sum, normal| sum + Vec3::from(normal).as_dvec3());

    if !Self::orient_to_normal(fitted.get_local(normal), &mut fitted) {
      return Err(String::from(
        "its thinnest axis is not the one its faces face along most (\"Invalid climable object found\")",
      ));
    }

    let frame: Affine3d = fitted.get_frame();
    let half: Vector3d = Vector3d::from(fitted.half.as_vec3());

    Ok(AlifeObject {
      header: SpawnPacketHeader {
        id: u16::MAX,
        net_action: 1,
        section: String::from(Self::SECTION),
        name: name.to_owned(),
        script_game_id: 0,
        script_rp: 0xFE,
        position: frame.translation,
        direction: frame.get_xyz(),
        respawn_time: 0,
        parent_id: u16::MAX,
        phantom_id: u16::MAX,
        script_flags: 33,
        version: 128,
        game_type: u16::MAX,
        script_version: 12,
        client_data: Vec::new(),
        spawn_id: SpawnId::NONE,
      },
      clsid: ClsId::OClmbl,
      inherited: AlifeObjectInherited::CseAlifeObjectClimable(Box::new(AlifeObjectClimable {
        base: AlifeObjectShape {
          base: AlifeObjectAbstract {
            game_vertex_id: GameVertexId::NONE,
            distance: 0.0,
            direct_control: 1,
            level_vertex_id: u32::MAX,
            flags: 0xFFFF_FFBF,
            custom_data: String::new(),
            story_id: u32::MAX,
            spawn_story_id: u32::MAX,
          },
          shape: vec![Shape::Box(Affine3d {
            x_axis: Vector3d::new(half.x, 0.0, 0.0),
            y_axis: Vector3d::new(0.0, half.y, 0.0),
            z_axis: Vector3d::new(0.0, 0.0, half.z),
            translation: Vector3d::ZERO,
          })],
        },
        game_material: part
          .last()
          .map(|face| {
            self.parts.surfaces[self.parts.faces[*face].surface]
              .game_material
              .clone()
          })
          .unwrap_or_default(),
      })),
    })
  }

  /// Turns the box so its thinnest axis points along `local`, the summed face normal in the box's frame
  /// (`OrientToNorm`).
  ///
  /// Returns false when the normal leans most on another axis. Turning flips that axis and the next, which keeps the
  /// box right-handed.
  fn orient_to_normal(local: DVec3, fitted: &mut LevelBuildPartBox) -> bool {
    let (mut most, mut thinnest) = (0, 0);

    for axis in 1..3 {
      if local[axis].abs() > local[most].abs() {
        most = axis;
      }

      if fitted.half[axis] < fitted.half[thinnest] {
        thinnest = axis;
      }
    }

    if most != thinnest {
      return false;
    }

    if local[most] < 0.0 {
      for axis in [most, (most + 1) % 3] {
        fitted.axes[axis] = -fitted.axes[axis];
      }
    }

    true
  }
}
