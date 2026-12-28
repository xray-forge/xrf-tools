use xray_level::{BuildPrjFace, BuildPrjFile, BuildPrjMuModel, BuildPrjMuReference};
use xrf_error::{XrfError, XrfResult};
use xrf_math::{Matrix4x4, Vector3d};

use crate::geometry::model::geometry_placement_sum::GeometryPlacementSum;

/// Summing order of a placed face's corners, by corner and then by axis.
pub(crate) type GeometryFaceSums = [[GeometryPlacementSum; 3]; 3];

/// Places multi-use models' faces and points in the level by their references (`xrMU_Reference`).
pub(crate) struct GeometryPlacement;

impl GeometryPlacement {
  /// Summing order of SDK 0.7's `xrMU_Model::export_cform_rcast`, for the ray model.
  pub(crate) const RAY_MODEL_SUMS: GeometryFaceSums = {
    use GeometryPlacementSum::{Ordered, YzFirst};

    [[YzFirst; 3], [YzFirst; 3], [Ordered; 3]]
  };

  /// Summing order of SDK 0.7's `xrMU_Reference::export_cform_game`, for the collision form.
  pub(crate) const COLLISION_SUMS: GeometryFaceSums = {
    use GeometryPlacementSum::{Ordered, XzFirst, YzFirst};

    [[YzFirst, XzFirst, XzFirst], [Ordered; 3], [Ordered; 3]]
  };

  /// Returns the model that reference `index` of `project` places.
  ///
  /// # Errors
  ///
  /// Returns an error for a model the project lacks.
  pub(crate) fn get_model<'a>(
    project: &'a BuildPrjFile,
    index: usize,
    reference: &BuildPrjMuReference,
  ) -> XrfResult<&'a BuildPrjMuModel> {
    project.mu_models.get(reference.model as usize).ok_or_else(|| {
      XrfError::invalid(format!(
        "build.prj multi-use reference {index} names model {} of {}",
        reference.model,
        project.mu_models.len()
      ))
    })
  }

  /// Returns the corners of face `number` of `model` placed by `reference`, each transformed in the order of `sums`.
  ///
  /// # Errors
  ///
  /// Returns an error for a corner that names a missing vertex.
  pub(crate) fn place(
    model: &BuildPrjMuModel,
    number: usize,
    face: &BuildPrjFace,
    reference: &BuildPrjMuReference,
    sums: &GeometryFaceSums,
  ) -> XrfResult<[Vector3d; 3]> {
    let corner = |index: u32| {
      model.vertices.get(index as usize).ok_or_else(|| {
        XrfError::invalid(format!(
          "Multi-use model {} face {number} names vertex {index} of {}",
          model.name,
          model.vertices.len()
        ))
      })
    };

    Ok([
      Self::transform_by(&reference.transform, corner(face.vertices[0])?, &sums[0]),
      Self::transform_by(&reference.transform, corner(face.vertices[1])?, &sums[1]),
      Self::transform_by(&reference.transform, corner(face.vertices[2])?, &sums[2]),
    ])
  }

  /// Transforms `point` as a row vector, summed left to right with the translation last (`Fmatrix::transform_tiny`).
  pub(crate) fn transform(matrix: &Matrix4x4, point: &Vector3d) -> Vector3d {
    Self::transform_by(matrix, point, &[GeometryPlacementSum::Ordered; 3])
  }

  /// Transforms `point` as `Fmatrix::transform_tiny` does, with each axis summed in single precision in the order of
  /// `sums`.
  pub(crate) fn transform_by(matrix: &Matrix4x4, point: &Vector3d, sums: &[GeometryPlacementSum; 3]) -> Vector3d {
    let m: &[f32; Matrix4x4::ELEMENTS] = &matrix.values;
    let axis = |axis: usize| {
      sums[axis].sum(
        point.x * m[axis],
        point.y * m[axis + 4],
        point.z * m[axis + 8],
        m[axis + 12],
      )
    };

    Vector3d::new(axis(0), axis(1), axis(2))
  }
}
