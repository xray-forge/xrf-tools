use xrf_renderer_contract::StaticLayout;

use crate::scene::static_scene::geometry::static_geometry_base::StaticGeometryBase;
use crate::scene::static_scene::geometry::static_geometry_source::StaticGeometrySource;

/// One geometry an item writes: its layout, where its vertices and indices start in the item's ranges, and where they
/// are read from.
pub(crate) struct StaticGeometryRun<'a> {
  pub layout: StaticLayout,
  pub base: StaticGeometryBase,
  pub source: StaticGeometrySource<'a>,
}
