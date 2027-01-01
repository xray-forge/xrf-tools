use xrf_material::Material;
use xrf_math::glam::Vec3;
use xrf_renderer_contract::{StaticMeshDescription, StaticModel, StaticModelDescription};
use xrf_visual::{VisualBounds, VisualDrawRange, VisualGeometry, VisualPackage, VisualPart};

use crate::host::spawn::world_model_skeleton::WorldModelSkeleton;

/// Visual of spawned objects, packed and posed, with the material of each submesh.
#[derive(Debug)]
pub struct WorldSpawnModel {
  /// Name of the visual, as in [`crate::WorldLevelSpawn::visuals`].
  pub name: String,
  /// Geometry, posed with its skin baked in, or still skinned when [`Self::skeleton`] is set.
  pub package: VisualPackage,
  /// Material of each submesh, in submesh order; one past the list has the default material.
  pub materials: Vec<Material>,
  /// Skeleton of a model the world poses, or `None` for one that is already posed.
  pub skeleton: Option<WorldModelSkeleton>,
}

impl WorldSpawnModel {
  /// Packs the model for the renderer at `detail`, from 0 for its finest level to 1 for its coarsest.
  ///
  /// `color_id` numbers the flat colour it is drawn in without textures. Only the chosen level is packed, as a
  /// progressive mesh holds hundreds of them.
  pub fn pack(&self, color_id: u16, detail: f32) -> StaticModel {
    let VisualBounds {
      bounding_box,
      bounding_sphere,
    } = &self.package.description.declared_bounds;
    let is_skinned: bool = self
      .package
      .description
      .submeshes
      .iter()
      .any(|submesh| submesh.geometry().is_some_and(|geometry| geometry.is_skinned));

    StaticModel::pack(
      StaticModelDescription {
        meshes: self
          .package
          .list_drawn()
          .map(|part| self.describe_mesh(part, detail))
          .collect(),
        sphere: Vec3::from(&bounding_sphere.center).extend(bounding_sphere.radius),
        bounds: [Vec3::from(&bounding_box.min), Vec3::from(&bounding_box.max)],
        bones: is_skinned.then_some(self.package.description.bones.len() as u32),
      },
      color_id,
    )
  }

  /// Describes one submesh at `detail`, with its material.
  fn describe_mesh<'a>(
    &self,
    VisualPart {
      submesh,
      geometry,
      mesh,
    }: VisualPart<'a>,
    detail: f32,
  ) -> StaticMeshDescription<'a> {
    let level: VisualDrawRange = Self::pick_level(geometry, detail);

    StaticMeshDescription {
      positions: &mesh.positions,
      normals: &mesh.normals,
      tangents: &mesh.tangents,
      binormals: &mesh.binormals,
      uvs: &mesh.uvs,
      skin: mesh.skin.as_ref(),
      indices: &mesh.indices,
      drawn: level.start as usize..level.start as usize + level.count as usize,
      material: self.materials.get(submesh.index as usize).cloned().unwrap_or_default(),
    }
  }

  /// Returns the detail level nearest to `detail`, as the viewers choose it.
  fn pick_level(geometry: &VisualGeometry, detail: f32) -> VisualDrawRange {
    let coarsest: usize = geometry.detail_levels.len().saturating_sub(1);
    let chosen: usize = (detail.clamp(0.0, 1.0) * coarsest as f32).round() as usize;

    geometry
      .detail_levels
      .get(chosen)
      .copied()
      .unwrap_or_else(|| geometry.get_default_level())
  }
}
