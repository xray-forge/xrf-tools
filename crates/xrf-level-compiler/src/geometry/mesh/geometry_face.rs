use xrf_math::{Vector2d, Vector3d};

/// Face of a level's static geometry as xrLC works on it (`Face`).
#[derive(Clone, Debug, PartialEq)]
pub struct GeometryFace {
  /// Corners, by index into the mesh's vertices.
  pub vertices: [u32; 3],
  /// Base texture coordinate at each corner.
  pub texture_coordinates: [Vector2d; 3],
  /// Index into `build.prj`'s material table.
  pub material: u16,
  /// Game material id in `gamemtl.xr`.
  pub game_material: u32,
  /// Editor's edge flags, `sm_group`.
  ///
  /// Bits 0 to 2 are the edges, set for a hard one. Bit 3 marks the back of a two-sided surface, whose edges count the
  /// other way round.
  pub smoothing: u32,
  /// Index of the `build.prj` face it is, or was cut from.
  pub source: u32,
}

impl GeometryFace {
  /// Flag of the back of a two-sided surface, `backface_flag`.
  pub const BACK_FACE: u32 = 1 << 3;

  /// Corners at the ends of each edge, `edge2idx`.
  pub const EDGES: [[usize; 2]; 3] = [[0, 1], [1, 2], [2, 0]];

  /// Returns whether the face is the back of a two-sided surface (`is_backface`).
  pub fn is_back_face(&self) -> bool {
    self.smoothing & Self::BACK_FACE != 0
  }

  /// Returns whether edge `edge` is soft, with its bit clear (`is_soft_edge`).
  pub fn is_soft_edge(&self, edge: usize) -> bool {
    self.smoothing & (1 << self.get_edge_bit(edge)) == 0
  }

  /// Makes edge `edge` soft or hard (`set_soft_edge`).
  pub fn set_soft_edge(&mut self, edge: usize, is_soft: bool) {
    let bit: u32 = 1 << self.get_edge_bit(edge);

    if is_soft {
      self.smoothing &= !bit;
    } else {
      self.smoothing |= bit;
    }
  }

  /// Marks the face as a back face or not (`set_backface`).
  pub fn set_back_face(&mut self, is_back_face: bool) {
    if is_back_face {
      self.smoothing |= Self::BACK_FACE;
    } else {
      self.smoothing &= !Self::BACK_FACE;
    }
  }

  /// Returns the positions of the face's corners.
  pub fn get_corners(&self, positions: &[Vector3d]) -> [Vector3d; 3] {
    self.vertices.map(|vertex| positions[vertex as usize])
  }

  /// Returns the corner at `vertex`, or `None` when the face lacks it (`VIndex`).
  pub fn get_corner(&self, vertex: u32) -> Option<usize> {
    self.vertices.iter().position(|corner| *corner == vertex)
  }

  /// Returns the flag bit of edge `edge` (`convert_edge_index`); a back face's edges count the other way round.
  fn get_edge_bit(&self, edge: usize) -> usize {
    if self.is_back_face() { (4 - edge) % 3 } else { edge }
  }
}
