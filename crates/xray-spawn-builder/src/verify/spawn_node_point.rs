use xray_spawn::{ArtefactSpawnPoint, GraphLevelPoint};
use xrf_math::Vector3d;

/// A point on an AI map node: a level point of a game graph or an artefact point.
pub(crate) struct SpawnNodePoint<'a> {
  pub(crate) node: u32,
  pub(crate) position: &'a Vector3d,
  pub(crate) distance: f32,
}

impl<'a> From<&'a GraphLevelPoint> for SpawnNodePoint<'a> {
  fn from(point: &'a GraphLevelPoint) -> Self {
    Self {
      node: point.level_vertex_id,
      position: &point.position,
      distance: point.distance,
    }
  }
}

impl<'a> From<&'a ArtefactSpawnPoint> for SpawnNodePoint<'a> {
  fn from(point: &'a ArtefactSpawnPoint) -> Self {
    Self {
      node: point.level_vertex_id,
      position: &point.position,
      distance: point.distance,
    }
  }
}
