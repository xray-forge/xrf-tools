use std::collections::HashMap;

use xrf_editable_level::EditableSceneObject;
use xrf_editable_object::{EditableMeshNormals, EditableObjectFile, EditableSurface, EditableVMapKind};
use xrf_error::{XrfError, XrfResult};
use xrf_gamemtl::{GameMtlFile, GameMtlMaterial};
use xrf_geometry::{PointWelder, SymmetricEigen};
use xrf_math::glam::{DVec3, Vec3};
use xrf_math::{Matrix4x4, Vector2d, Vector3d};

use crate::level::build::level_build_part_box::LevelBuildPartBox;
use crate::level::build::level_build_part_face::LevelBuildPartFace;
use crate::level::build::level_build_part_groups::LevelBuildPartGroups;
use crate::level::build::level_build_surfaces::LevelBuildSurfaces;
use crate::object::compile::geometry::source::mesh_corners::MeshCorners;

/// The static objects' faces whose game material carries one flag, split into the parts a build cuts out of the
/// geometry, `CGeomPartExtractor`: placed, their points welded within `EPS_L`, and grouped by shared points.
///
/// The ladders and the breakables are made of them.
pub(crate) struct LevelBuildParts {
  /// `SGameMtl`'s flag a surface's game material must carry for its faces to be gathered.
  flag: u32,
  pub(crate) faces: Vec<LevelBuildPartFace>,
  /// Each surface a face names, once per object and surface name.
  pub(crate) surfaces: Vec<EditableSurface>,
  /// Each surface's object reference, in the order of `surfaces`.
  pub(crate) surface_objects: Vec<String>,
  surface_index: HashMap<(String, String), usize>,
  points: PointWelder,
}

impl LevelBuildParts {
  pub(crate) fn new(flag: u32) -> Self {
    Self {
      flag,
      faces: Vec::new(),
      surfaces: Vec::new(),
      surface_objects: Vec::new(),
      surface_index: HashMap::new(),
      points: PointWelder::default(),
    }
  }

  /// Adds every face of `object`, placed by `placed`, whose game material carries the flag, with the editor's corner
  /// normals (`GenerateVNormals`) and first map's texture coordinates (`GetFaceTC`).
  ///
  /// # Errors
  ///
  /// Returns an error, as the Build stops, for a game material the library lacks, a face naming a surface or point
  /// its object lacks, or a mesh whose normals do not compute.
  pub(crate) fn add_object(
    &mut self,
    placed: &EditableSceneObject,
    object: &EditableObjectFile,
    game_materials: &GameMtlFile,
  ) -> XrfResult {
    let matrix: Matrix4x4 = placed.object.transform.to_matrix();
    let surfaces: LevelBuildSurfaces<'_> = LevelBuildSurfaces::of(placed, object);

    for mesh in object.meshes.iter().flatten() {
      let mut corner_data: Option<(EditableMeshNormals, Vec<[Vector2d; 3]>)> = None;

      for (surface, surface_faces) in surfaces.get_groups(mesh)? {
        let material: &GameMtlMaterial = game_materials
          .find_material_by_name(&surface.game_material)
          .ok_or_else(|| {
            XrfError::new_invalid_error(format!(
              "Object '{}', surface '{}' contain undefined game material.",
              placed.reference, surface.name
            ))
          })?;

        if material.flags & self.flag == 0 {
          continue;
        }

        if corner_data.is_none() {
          corner_data = Some((EditableMeshNormals::of(mesh)?, Self::read_texture_coordinates(mesh)?));
        }

        let (normals, uvs) = corner_data
          .as_ref()
          .map(|(normals, uvs)| (normals.corners.as_slice(), uvs.as_slice()))
          .unwrap_or_default();
        let surface: usize = self.intern_surface(&placed.reference, surface);

        for face in &surface_faces.faces {
          let index: usize = *face as usize;
          let corners = mesh
            .faces
            .get(index)
            .ok_or_else(|| XrfError::new_invalid_error(format!("Mesh '{}' names face {face}", mesh.name)))?
            .corners;
          let mut placed_corners: [Vector3d; 3] = [Vector3d::ZERO; 3];

          for (target, corner) in placed_corners.iter_mut().zip(&corners) {
            *target = matrix.transform_point(mesh.points.get(corner.point as usize).ok_or_else(|| {
              XrfError::new_invalid_error(format!("Mesh '{}' face {face} names a point it lacks", mesh.name))
            })?);
          }

          let normals: [Vector3d; 3] = normals[index].map(|normal| {
            let turned: Vector3d = matrix.transform_direction(&normal);

            &turned * (1.0 / turned.length().max(f32::EPSILON))
          });
          let points: [u32; 3] = placed_corners.map(|corner| self.points.weld(&corner));

          self.faces.push(LevelBuildPartFace {
            corners: placed_corners,
            points,
            normals,
            texture_coordinates: uvs[index],
            surface,
          });
        }
      }
    }

    Ok(())
  }

  /// The parts the faces group into, with the point index their neighbours are found through.
  pub(crate) fn group(&self) -> LevelBuildPartGroups {
    LevelBuildPartGroups::of(&self.faces, self.points.get_points().len())
  }

  /// The box of `part`'s triangles, `RAPIDMinBox` with `ComputeOBB_RAPID`'s right-handed axes: the area-weighted
  /// covariance's eigenvectors, the largest first.
  ///
  /// Done in double precision about the first corner, since the editor's single precision on level coordinates turns
  /// a box by noise.
  pub(crate) fn fit_box(&self, part: &[usize]) -> Option<LevelBuildPartBox> {
    let corners: Vec<DVec3> = part
      .iter()
      .flat_map(|face| self.faces[*face].corners)
      .map(|point| Vec3::from(point).as_dvec3())
      .collect();
    let origin: DVec3 = *corners.first()?;
    let local: Vec<DVec3> = corners.iter().map(|corner| *corner - origin).collect();
    let triangles: &[[DVec3; 3]] = local.as_chunks::<3>().0;
    let areas: Vec<f64> = triangles
      .iter()
      .map(|triangle| (triangle[1] - triangle[0]).cross(triangle[2] - triangle[0]).length() / 2.0)
      .collect();
    // A triangle of no area counts with the least area of the others, or 1 where every one has none.
    let least: f64 = areas
      .iter()
      .copied()
      .filter(|area| *area > 0.0)
      .reduce(f64::min)
      .unwrap_or(1.0);
    let (mut total, mut mean, mut second) = (0.0, DVec3::ZERO, [[0.0; 3]; 3]);

    for (triangle, area) in triangles.iter().zip(&areas) {
      let [p, q, r] = *triangle;
      let centroid: DVec3 = (p + q + r) / 3.0;
      let weight: f64 = if *area > 0.0 { *area } else { least };

      total += weight;
      mean += centroid * weight;

      for (row, cells) in second.iter_mut().enumerate() {
        for (column, cell) in cells.iter_mut().enumerate() {
          let corners_moment: f64 = p[row] * p[column] + q[row] * q[column] + r[row] * r[column];

          *cell += if *area > 0.0 {
            area * (9.0 * centroid[row] * centroid[column] + corners_moment) / 12.0
          } else {
            corners_moment
          };
        }
      }
    }

    let covariance: [[f64; 3]; 3] =
      [0, 1, 2].map(|row| [0, 1, 2].map(|column| second[row][column] - mean[row] * mean[column] / total));
    let eigen: SymmetricEigen = SymmetricEigen::of(covariance);
    let mut order: [usize; 3] = [0, 1, 2];

    order.swap(0, eigen.get_greatest());

    let mut axes: [DVec3; 3] = order.map(|column| eigen.vectors[column]);

    axes[0] = axes[1].cross(axes[2]);
    axes[1] = axes[2].cross(axes[0]);

    let (mut low, mut high) = (DVec3::MAX, DVec3::MIN);

    for corner in &local {
      let along: DVec3 = DVec3::from_array(axes.map(|axis| axis.dot(*corner)));

      low = low.min(along);
      high = high.max(along);
    }

    let middle: DVec3 = DVec3::from_array([0, 1, 2].map(|axis| f64::midpoint(low[axis], high[axis])));

    Some(LevelBuildPartBox {
      centre: origin + middle.x * axes[0] + middle.y * axes[1] + middle.z * axes[2],
      axes,
      half: (high - low) / 2.0,
    })
  }

  /// The surface's index, appended the first time `object` names it.
  fn intern_surface(&mut self, object: &str, surface: &EditableSurface) -> usize {
    let key: (String, String) = (object.to_owned(), surface.name.clone());

    if let Some(index) = self.surface_index.get(&key) {
      return *index;
    }

    self.surfaces.push(surface.clone());
    self.surface_objects.push(key.0.clone());
    self.surface_index.insert(key, self.surfaces.len() - 1);
    self.surfaces.len() - 1
  }

  /// Each face's texture coordinates from its first map (`GetFaceTC`), zero where a corner names none.
  fn read_texture_coordinates(mesh: &xrf_editable_object::EditableMesh) -> XrfResult<Vec<[Vector2d; 3]>> {
    MeshCorners::without_normals(mesh).read_faces(|corner| {
      Ok(
        corner
          .entries
          .iter()
          .find(|entry| entry.vmap.kind == EditableVMapKind::Uv)
          .and_then(|entry| match entry.values {
            [u, v, ..] => Some(Vector2d::new(*u, *v)),
            _ => None,
          })
          .unwrap_or(Vector2d::ZERO),
      )
    })
  }
}
