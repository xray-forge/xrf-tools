/// First entry of a polygon in each list of the mesh. The next polygon's starts are the ends.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub(crate) struct PolygonStarts {
  pub(crate) corner: u32,
  pub(crate) portal: u32,
  pub(crate) link: u32,
  pub(crate) height_vertex: u32,
  pub(crate) height_triangle: u32,
}
