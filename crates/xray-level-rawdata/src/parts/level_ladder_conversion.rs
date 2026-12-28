use xray_editable_level::EditableObjectTransform;
use xray_object_rawdata::{LevelVisualGeometry, ObjectDecompiler, SurfaceDress};
use xray_spawn::{AlifeObject, AlifeObjectInherited, Shape};
use xrf_error::XrfResult;
use xrf_math::{Affine3d, Vector3d};

use crate::entities::level_entity_conversion::LevelEntityConversion;
use crate::geometry::level_decompiled_object::LevelDecompiledObject;
use crate::parts::level_decompiled_ladder::LevelDecompiledLadder;

/// Converts a level's ladders back into geometry that the Build cuts them from again.
///
/// The Build exports each climbable part as a `climable_object` of its box, the thinnest axis facing the way its faces
/// looked, with the game material from packet version 127 (`ESceneObjectTool::ExportClimableObjects`). The authored
/// faces are lost, so a ladder comes back as its box without the back face, which builds into the same box.
pub struct LevelLadderConversion;

impl LevelLadderConversion {
  /// Texture of a ladder object, as GSC dressed its own (`labx8.object`); the Build reads only the game material.
  pub const TEXTURE: &'static str = "prop\\prop_fake_ladder";
  /// Engine shader of a ladder object.
  pub const ENGINE_SHADER: &'static str = "def_shaders\\def_trans_v";
  /// Compiler shader of a ladder object.
  pub const COMPILER_SHADER: &'static str = "def_shaders\\def_kolizion_vertex";

  /// Game material of a ladder whose packet keeps none (before version 127), the one of every vanilla ladder but the
  /// wooden ones.
  pub const DEFAULT_GAME_MATERIAL: &'static str = "materials\\fake_ladders";

  /// Half thickness, in metres, below which a box is flat and only its front comes back.
  ///
  /// The Build's `f32` fit leaves a flat ladder a few micrometres thick, and side faces that thin give normals too
  /// rough for `OrientToNorm`.
  pub const FLAT_HALF_THICKNESS: f32 = 1e-4;

  /// Decompiles a ladder into `levels\<level>\<level>_ladder_<index>`, its pivot at the base of the box.
  ///
  /// Returns `None` for another entity, or one whose shape is not a single box.
  ///
  /// # Errors
  ///
  /// Returns an error when the box's faces do not decompile.
  pub fn decompile(name: &str, index: usize, entity: &AlifeObject) -> XrfResult<Option<LevelDecompiledLadder>> {
    let AlifeObjectInherited::CseAlifeObjectClimable(climable) = &entity.inherited else {
      return Ok(None);
    };
    let [Shape::Box(shape)] = climable.base.shape.as_slice() else {
      return Ok(None);
    };
    let half: [f32; 3] = [shape.x_axis.length(), shape.y_axis.length(), shape.z_axis.length()];
    let frame: Affine3d = Affine3d::from_xyz(&entity.header.direction);
    let base: Vector3d = Self::get_base(&half, &frame);
    let triangles: Vec<[Vector3d; 3]> = Self::get_faces(&half)
      .into_iter()
      .map(|triangle| triangle.map(|point| &point - &base))
      .collect();
    let is_material_inferred: bool = climable.game_material.is_empty();
    let dress: SurfaceDress = SurfaceDress {
      compiler_shader: String::from(Self::COMPILER_SHADER),
      game_material: if is_material_inferred {
        String::from(Self::DEFAULT_GAME_MATERIAL)
      } else {
        climable.game_material.clone()
      },
    };

    Ok(Some(LevelDecompiledLadder {
      object: LevelDecompiledObject {
        reference: format!("levels\\{name}\\{name}_ladder_{index}"),
        transform: EditableObjectTransform {
          position: &frame.transform_direction(&base) + &entity.header.position,
          // The packet's angles are for `setXYZ`, as a scene object's rotation is.
          rotation: entity.header.direction,
          scale: Vector3d::ONE,
        },
        source: String::from(LevelEntityConversion::SPAWN_FILE_NAME),
        decompile: ObjectDecompiler::decompile_level_geometry(&LevelVisualGeometry::of_triangles(
          Self::TEXTURE,
          Self::ENGINE_SHADER,
          &dress,
          &triangles,
        ))?,
      },
      is_material_inferred,
    }))
  }

  /// Returns the box's faces, wound outward, without the one behind its thinnest axis; only the front where the box is
  /// flat.
  fn get_faces(half: &[f32; 3]) -> Vec<[Vector3d; 3]> {
    let thin: usize = Self::get_thin_axis(half);
    let corner = |signs: [f32; 3]| Vector3d::new(signs[0] * half[0], signs[1] * half[1], signs[2] * half[2]);
    let mut faces: Vec<[Vector3d; 3]> = Vec::with_capacity(10);

    for axis in 0..3 {
      for sign in [1.0_f32, -1.0] {
        let is_front: bool = axis == thin && sign > 0.0;
        let is_back: bool = axis == thin && sign < 0.0;

        if is_back || (!is_front && half[thin] < Self::FLAT_HALF_THICKNESS) {
          continue;
        }

        // Corners go around the normal: along the next axis, then the one after.
        let (u, v) = ((axis + 1) % 3, (axis + 2) % 3);
        let at = |a: f32, b: f32| {
          let mut signs: [f32; 3] = [0.0; 3];

          signs[axis] = sign;
          signs[u] = a;
          signs[v] = b * sign;
          corner(signs)
        };
        let quad: [Vector3d; 4] = [at(-1.0, -1.0), at(1.0, -1.0), at(1.0, 1.0), at(-1.0, 1.0)];

        faces.push([quad[0], quad[1], quad[2]]);
        faces.push([quad[0], quad[2], quad[3]]);
      }
    }

    faces
  }

  /// Returns the box's thinnest axis, which the export turned the way the faces looked.
  fn get_thin_axis(half: &[f32; 3]) -> usize {
    (0..3)
      .min_by(|first, second| half[*first].total_cmp(&half[*second]))
      .unwrap_or(0)
  }

  /// Returns the middle of the box's lower end, along the other axis that rises most in the level.
  fn get_base(half: &[f32; 3], frame: &Affine3d) -> Vector3d {
    let thin: usize = Self::get_thin_axis(half);
    let axes: [Vector3d; 3] = [Vector3d::X, Vector3d::Y, Vector3d::Z];
    let (axis, rise) = (0..3)
      .filter(|axis| *axis != thin)
      .map(|axis| (axis, frame.transform_direction(&axes[axis]).y))
      .max_by(|first, second| first.1.abs().total_cmp(&second.1.abs()))
      .unwrap_or((1, 1.0));

    &axes[axis] * (-rise.signum() * half[axis])
  }
}
