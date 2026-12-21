use xrf_math::glam::Vec4;
use xrf_renderer_contract::StaticLayout;

use crate::scene::static_scene::geometry::static_cluster_run::StaticClusterRun;

/// A run of a level's strictly sorted translucent clusters, which a view draws back to front by its sphere after the
/// particles, as the engine draws its `mapSorted` surfaces: a sector section's, standing at the origin, or one place's
/// of an instanced mesh.
#[derive(Clone, Copy, Debug)]
pub(crate) struct StaticSortedRun {
  /// Its bounding sphere in the world.
  pub sphere: Vec4,
  /// The place it stands at, counted from its item's own first while it is gathered; none for the origin.
  pub place: Option<u32>,
  pub layout: StaticLayout,
  /// Its clusters, the first counted from its item's own first while it is gathered.
  pub clusters: StaticClusterRun,
}
