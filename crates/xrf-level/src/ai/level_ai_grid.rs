use xrf_error::{XrfError, XrfResult};
use xrf_math::{Aabb, EPS_L};

/// Grid of square cells a `level.ai` packs node positions over (`CLevelGraph::Initialize`, `vertex_position`; xrAI's
/// `CNodePositionCompressor`).
///
/// The first cell is centred on the box's lowest corner, and a packed cell is `x * row_length + z`. The compiler
/// ([`Self::compress_cell`]) and the game ([`Self::find_cell`]) round a point to a cell by different rules.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LevelAiGrid {
  min_x: f32,
  min_z: f32,
  cell_size: f32,
  row_length: u32,
  column_length: u32,
}

impl LevelAiGrid {
  /// Creates the grid of `cell_size` cells over `bounds`.
  ///
  /// # Errors
  ///
  /// Returns an error for a cell size that is not finite and positive, or a box that spans no cell along either side,
  /// since the engine divides every packed cell by the row length.
  pub fn new(bounds: &Aabb, cell_size: f32) -> XrfResult<Self> {
    if !cell_size.is_finite() || cell_size <= 0.0 {
      return Err(XrfError::invalid(format!(
        "AI map cell size {cell_size} is not a positive size"
      )));
    }

    let grid: Self = Self::covering(bounds, cell_size);

    if grid.row_length == 0 || grid.column_length == 0 || !grid.min_x.is_finite() || !grid.min_z.is_finite() {
      return Err(XrfError::invalid(format!(
        "AI map box from {:?} to {:?} spans no {cell_size} metre cell",
        bounds.min, bounds.max
      )));
    }

    Ok(grid)
  }

  /// Creates the grid as the engine computes it, unchecked; a side spanning no cell counts none.
  pub(crate) fn covering(bounds: &Aabb, cell_size: f32) -> Self {
    Self {
      min_x: bounds.min.x,
      min_z: bounds.min.z,
      cell_size,
      row_length: Self::count_cells(bounds.min.z, bounds.max.z, cell_size),
      column_length: Self::count_cells(bounds.min.x, bounds.max.x, cell_size),
    }
  }

  pub fn get_cell_size(&self) -> f32 {
    self.cell_size
  }

  /// Returns the cells along z, the stride of x in a packed cell (`m_row_length`).
  pub fn get_row_length(&self) -> u32 {
    self.row_length
  }

  /// Returns the cells along x (`m_column_length`).
  pub fn get_column_length(&self) -> u32 {
    self.column_length
  }

  /// Returns the packed cell xrAI writes a point in (`CNodePositionCompressor`): each axis
  /// `iFloor((value - min) * (1 / size) + EPS_L + 0.5)`.
  ///
  /// # Errors
  ///
  /// Returns an error when the point lies outside the grid or past a 32-bit cell number, which xrAI would wrap into
  /// another cell.
  pub fn compress_cell(&self, x: f32, z: f32) -> XrfResult<u32> {
    let reciprocal: f32 = 1.0 / self.cell_size;
    let axis = |value: f32, minimum: f32| ((value - minimum) * reciprocal + EPS_L + 0.5).floor() as i64;
    let (column, row) = (axis(x, self.min_x), axis(z, self.min_z));

    self
      .pack_cell(column, row)
      .ok_or_else(|| XrfError::invalid(format!("AI map point at x {x}, z {z} falls outside the map's cells")))
  }

  /// Returns the packed cell at `column` along x and `row` along z; `None` off the grid or past a 32-bit cell number.
  pub fn pack_cell(&self, column: i64, row: i64) -> Option<u32> {
    if !(0..i64::from(self.column_length)).contains(&column) || !(0..i64::from(self.row_length)).contains(&row) {
      return None;
    }

    // Column and row are both below 2^32, so the cell number fits `u64`.
    u32::try_from(column.unsigned_abs() * u64::from(self.row_length) + row.unsigned_abs()).ok()
  }

  /// Returns a packed cell's column along x and row along z (`unpack_xz`). With no row, every cell unpacks into the
  /// first row.
  pub fn unpack_cell(&self, packed: u32) -> (i64, i64) {
    let row_length: u32 = self.row_length.max(1);

    (i64::from(packed / row_length), i64::from(packed % row_length))
  }

  /// Returns the cell the game looks a point up in (`CLevelGraph::vertex_id`), along x and z.
  ///
  /// Each axis is `iFloor((value - min) / size + 0.5)`, unbounded, so a point off the grid gives a cell outside it.
  pub fn find_cell(&self, x: f32, z: f32) -> (i64, i64) {
    (
      ((x - self.min_x) / self.cell_size + 0.5).floor() as i64,
      ((z - self.min_z) / self.cell_size + 0.5).floor() as i64,
    )
  }

  /// Returns a packed cell's centre along x and z (`vertex_position`).
  pub fn unpack(&self, packed: u32) -> (f32, f32) {
    let (column, row): (i64, i64) = self.unpack_cell(packed);

    self.get_cell_position(column, row)
  }

  /// Returns the centre of the cell at `column` along x and `row` along z, which may lie off the grid.
  pub fn get_cell_position(&self, column: i64, row: i64) -> (f32, f32) {
    (
      column as f32 * self.cell_size + self.min_x,
      row as f32 * self.cell_size + self.min_z,
    )
  }

  /// Returns a grid side in cells as `CLevelGraph::Initialize` computes it,
  /// `iFloor(extent / cell_size + EPS_L + 1.5f)`.
  fn count_cells(minimum: f32, maximum: f32, cell_size: f32) -> u32 {
    ((maximum - minimum) / cell_size + EPS_L + 1.5).floor().max(0.0) as u32
  }
}
