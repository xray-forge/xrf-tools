use xray_level::{LevelAiFile, LevelAiGrid, LevelAiNode, LevelAiNodes};
use xrf_error::XrfResult;
use xrf_math::glam::Vec2;
use xrf_navigation_mesh::{WalkableCell, WalkableHeightfield};

/// Reader of X-Ray's world files into the game's own model.
pub struct XrayWorldImport;

impl XrayWorldImport {
  /// Revision of the cells [`Self::read_ai_map`] gives, for the key of a cache of what is built from them. Raise it
  /// when the same map gives other cells.
  pub const AI_MAP_REVISION: u32 = 1;

  /// Reads an AI map, `level.ai`: the ground its nodes stand for and the links between them, without cover and light.
  ///
  /// # Errors
  ///
  /// Returns an error when the map does not read, or a node links to one that is not beside it.
  pub fn read_ai_map(bytes: Vec<u8>) -> XrfResult<WalkableHeightfield> {
    let (file, nodes): (LevelAiFile, LevelAiNodes) = LevelAiFile::read_with_nodes_from_bytes(bytes)?;

    Self::create_heightfield(&file, &nodes)
  }

  /// Creates the walkable cells of an AI map's `nodes`, sorted by row where the map sorts them by column.
  fn create_heightfield(file: &LevelAiFile, nodes: &LevelAiNodes) -> XrfResult<WalkableHeightfield> {
    let grid: LevelAiGrid = file.header.get_grid()?;
    let mut cells: Vec<(u32, WalkableCell)> = (0..)
      .zip(nodes.iter_nodes())
      .map(|(index, node)| (index, Self::create_cell(file, &grid, &node)))
      .collect();

    cells.sort_by_key(|(_, cell)| (cell.row, cell.column));

    let mut places: Vec<u32> = vec![0; cells.len()];

    for (place, (index, _)) in (0..).zip(&cells) {
      places[*index as usize] = place;
    }

    let cells: Vec<WalkableCell> = cells
      .into_iter()
      .map(|(_, cell)| WalkableCell {
        links: cell
          .links
          .map(|to| places.get(to as usize).copied().unwrap_or(WalkableCell::NO_LINK)),
        ..cell
      })
      .collect();
    // The grid's own corner is the middle of its first cell.
    let (x, z): (f32, f32) = grid.get_cell_position(0, 0);

    WalkableHeightfield::new(
      Vec2::new(x, z) - Vec2::splat(grid.get_cell_size() / 2.0),
      grid.get_cell_size(),
      cells,
    )
  }

  /// Creates the cell of `node`, its links still to the map's nodes. Both list the four directions in one order.
  fn create_cell(file: &LevelAiFile, grid: &LevelAiGrid, node: &LevelAiNode) -> WalkableCell {
    // Both are parts of a 32-bit cell number.
    let (column, row): (i64, i64) = grid.unpack_cell(node.packed_xz);

    WalkableCell {
      column: column as u32,
      row: row as u32,
      height: file.header.get_node_position(node).y,
      links: node.links,
    }
  }
}
