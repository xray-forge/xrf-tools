use xrf_collections::HashMap;
use xrf_math::Vector3d;

use crate::object::verify::material_vertex::MaterialVertex;
use crate::object::verify::ogf_material_geometry::OgfMaterialGeometry;

/// Faces placed in the world, each taken once by a face lying on it within [`Self::TOLERANCE`].
///
/// Two frames round one face differently, so positions cannot be matched by their bits. A face is filed under the grid
/// cell of its middle, and looked for there and in the cells around.
pub(crate) struct PlacedFaceGrid {
  faces: Vec<[MaterialVertex; 3]>,
  cells: HashMap<[i64; 3], Vec<usize>>,
  is_taken: Vec<bool>,
}

impl PlacedFaceGrid {
  /// Distance along each axis within which two placed corners are one, in metres.
  const TOLERANCE: f32 = 0.001;

  /// Difference along each axis within which two placed normals are one, half a degree.
  ///
  /// Each build smooths normals in its own frame, and the editor from corners rounded at the level's scale. This turns
  /// the normal of a small face by a few thousandths.
  const NORMAL_TOLERANCE: f32 = 0.01;

  /// Side of a cell, past the tolerance so that two faces lying on each other are filed at most one cell apart.
  const CELL_SIZE: f32 = 0.01;

  pub(crate) fn new(faces: Vec<[MaterialVertex; 3]>) -> Self {
    let mut cells: HashMap<[i64; 3], Vec<usize>> = HashMap::default();

    for (index, face) in faces.iter().enumerate() {
      cells.entry(Self::get_cell(face)).or_default().push(index);
    }

    Self {
      is_taken: vec![false; faces.len()],
      faces,
      cells,
    }
  }

  /// Takes a free face that `face` lies on, and returns whether there was one.
  ///
  /// The corners are compared in winding order from any start, by position within [`Self::TOLERANCE`], normal within
  /// [`Self::NORMAL_TOLERANCE`] and texture coordinate.
  pub(crate) fn take(&mut self, face: &[MaterialVertex; 3]) -> bool {
    let [x, y, z] = Self::get_cell(face);
    let found: Option<usize> = (-1..=1)
      .flat_map(|dx| (-1..=1).flat_map(move |dy| (-1..=1).map(move |dz| [x + dx, y + dy, z + dz])))
      .filter_map(|cell| self.cells.get(&cell))
      .flatten()
      .copied()
      .find(|index| !self.is_taken[*index] && Self::is_on(face, &self.faces[*index]));

    if let Some(index) = found {
      self.is_taken[index] = true;
    }

    found.is_some()
  }

  /// Counts the faces not yet taken.
  pub(crate) fn count_left(&self) -> usize {
    self.is_taken.iter().filter(|is_taken| !**is_taken).count()
  }

  fn is_on(face: &[MaterialVertex; 3], other: &[MaterialVertex; 3]) -> bool {
    (0..3).any(|start| (0..3).all(|index| Self::is_same_corner(&face[index], &other[(start + index) % 3])))
  }

  fn is_same_corner(corner: &MaterialVertex, other: &MaterialVertex) -> bool {
    let is_near = |first: &Vector3d, second: &Vector3d, tolerance: f32| {
      first
        .to_array()
        .iter()
        .zip(second.to_array())
        .all(|(a, b)| (a - b).abs() <= tolerance)
    };

    is_near(&corner.position, &other.position, Self::TOLERANCE)
      && is_near(&corner.normal, &other.normal, Self::NORMAL_TOLERANCE)
      && OgfMaterialGeometry::is_same_texture_coordinate(corner, other)
  }

  /// Returns the cell of the middle of `face`.
  fn get_cell(face: &[MaterialVertex; 3]) -> [i64; 3] {
    std::array::from_fn(|axis| {
      let middle: f32 = face.iter().map(|corner| corner.position.to_array()[axis]).sum::<f32>() / 3.0;

      (middle / Self::CELL_SIZE).floor() as i64
    })
  }
}
