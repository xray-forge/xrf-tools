use xrf_renderer_contract::VertexLayout;

use crate::scene::static_scene::geometry::static_geometry_base::StaticGeometryBase;
use crate::scene::static_scene::geometry::static_geometry_source::StaticGeometrySource;

/// Geometry an item writes: its layout, its first vertex and index in the item's ranges, and its source.
pub(crate) struct StaticGeometryRun<'a> {
  pub layout: VertexLayout,
  pub base: StaticGeometryBase,
  pub source: StaticGeometrySource<'a>,
}
