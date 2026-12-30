use xrf_math::Vector3d;

use crate::geometry::visual::geometry_visual::GeometryVisual;

/// Visuals of a multi-use model, built once and placed by each of its references (`xrMU_Model::calc_ogf`).
#[derive(Clone, Debug, PartialEq)]
pub struct GeometryModel {
  /// One visual a rendered material, in material order, or several when it has more faces than one visual holds.
  pub visuals: Vec<GeometryVisual>,
  /// Origin of the wind terms (`export_geometry`): the middle of the model's box across, at its lowest height.
  pub(crate) wind_base: Vector3d,
  /// Height of the model, the unit of the wind terms.
  pub(crate) wind_height: f32,
  /// Positions of the split vertices, for a LOD's light.
  pub positions: Vec<Vector3d>,
}
