use xrf_math::glam::Vec4;
use xrf_renderer_contract::StaticLayout;

use crate::scene::static_scene::geometry::static_cluster_run::StaticClusterRun;

/// Run of a level's strictly sorted translucent clusters, drawn back to front after the particles like the engine's
/// `mapSorted` surfaces.
///
/// It belongs to a sector section, standing at the origin, or to one place of an instanced mesh.
#[derive(Clone, Copy, Debug)]
pub(crate) struct StaticSortedRun {
  /// World bounding sphere.
  pub sphere: Vec4,
  /// Place it stands at, relative to its item while gathered; `None` for the origin.
  pub place: Option<u32>,
  pub layout: StaticLayout,
  /// Clusters, relative to its item while gathered.
  pub clusters: StaticClusterRun,
}
