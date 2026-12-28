//! Recast's part of the work, through its port `rerecast`: from a tile's regions to its polygons and heights. Nothing
//! outside this module knows its types.

pub(crate) mod lone_cells;
pub(crate) mod outline_side;
pub(crate) mod outline_sides;
pub(crate) mod polygon_reader;
pub(crate) mod recast_field;
pub(crate) mod recast_mesh;
pub(crate) mod tile_mesher;
