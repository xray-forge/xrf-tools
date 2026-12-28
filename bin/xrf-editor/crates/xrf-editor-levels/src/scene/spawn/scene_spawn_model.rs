use xray_editable_level::EditableObjectTransform;
use xrf_extension::XrayExtension;
use xrf_math::glam::{Mat4, Vec3};
use xrf_math::{Aabb, Sphere, Vector3d};
use xrf_visual::VisualBounds;

use crate::scene::{SceneObjectId, SceneRenderSpace};

/// Spawn point with its entity's model: the visual its packet names, found in the scene's game data.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct SceneSpawnModel {
  pub id: SceneObjectId,
  /// Visual named by the entity's packet: a path below the game data's meshes.
  pub visual: String,
  pub transform: EditableObjectTransform,
  /// Whether the visual reads and has geometry to draw. If not, the spawn point keeps its icon, and loading the model
  /// reports the reason.
  pub is_drawn: bool,
}

impl SceneSpawnModel {
  /// Returns the renderer's name for the model of `visual`: its file name, whose extension no library object reference
  /// has.
  pub(crate) fn format_model_name(visual: &str) -> String {
    format!("{visual}.{}", XrayExtension::Ogf.as_str())
  }

  /// Returns the renderer's name for this model.
  pub(crate) fn get_model_name(&self) -> String {
    Self::format_model_name(&self.visual)
  }

  /// Returns the spawn point's transform in renderer space, as sixteen column-major floats.
  pub(crate) fn get_render_transform(&self) -> [f32; 16] {
    SceneRenderSpace::place(&self.transform)
  }

  /// Returns the sphere around the model's renderer space `bounds` box, placed at the spawn point.
  pub(crate) fn place_bounds(&self, bounds: &VisualBounds) -> Sphere {
    let placement: Mat4 = Mat4::from_cols_array(&self.get_render_transform());
    let Aabb { min, max } = bounds.bounding_box;
    let place = |corner: usize| -> Vector3d {
      let placed: Vec3 = placement.transform_point3(Vec3::new(
        if corner & 1 == 0 { min.x } else { max.x },
        if corner & 2 == 0 { min.y } else { max.y },
        if corner & 4 == 0 { min.z } else { max.z },
      ));

      Vector3d::from(placed)
    };
    let mut placed: Aabb = Aabb::of_point(&place(0));

    for corner in 1..8 {
      placed.include_point(&place(corner));
    }

    placed.get_bounding_sphere()
  }
}
