use xrf_collections::HashSet;
use xrf_error::{XrfError, XrfResult};
use xrf_geometry::SpatialHash;
use xrf_math::{EPS_L, Vector2d, Vector3d};

use crate::geometry::visual::geometry_fast_path::GeometryFastPath;
use crate::geometry::visual::geometry_visual::GeometryVisual;
use crate::geometry::visual::geometry_visual_vertex::GeometryVisualVertex;

/// Builds a visual face by face, finding similar vertices and repeated faces through hashes.
///
/// A corner welds to the first similar vertex, as in xrLC's scan.
pub(crate) struct GeometryVisualBuilder {
  visual: GeometryVisual,
  /// One texel of each coordinate channel's texture, within which coordinates weld.
  texel: Vec<Vector2d>,
  fast_path: GeometryFastPath,
  vertices: SpatialHash,
  fast_vertices: SpatialHash,
  /// Vertices of each face, sorted so every winding compares equal.
  faces: HashSet<[u16; 3]>,
}

impl GeometryVisualBuilder {
  /// Creates a builder of `visual`, which must hold no geometry.
  pub(crate) fn new(visual: GeometryVisual, texel: Vec<Vector2d>, fast_path: GeometryFastPath) -> Self {
    Self {
      visual,
      texel,
      fast_path,
      vertices: SpatialHash::new(EPS_L),
      fast_vertices: SpatialHash::new(EPS_L),
      faces: HashSet::default(),
    }
  }

  /// Returns the visual of the added faces.
  pub(crate) fn build(self) -> GeometryVisual {
    self.visual
  }

  /// Adds a face, welding each corner to the first similar vertex ([`Self::is_similar`]) or adding it
  /// (`OGF::_BuildFace`).
  ///
  /// A degenerate face drops the vertices it added. A repeated one is left out, but its vertices stay.
  ///
  /// # Errors
  ///
  /// Returns an error for a 65,536th vertex, where xrLC wraps onto another one; it cannot happen within
  /// [`GeometryVisual::FACE_LIMIT`] faces.
  pub(crate) fn add_face(&mut self, corners: [GeometryVisualVertex; 3]) -> XrfResult {
    let held: usize = self.visual.vertices.len();
    let [first, second, third] = corners;
    let face: [u16; 3] = [self.weld(first)?, self.weld(second)?, self.weld(third)?];

    if Self::is_degenerate(&face) {
      self.visual.vertices.truncate(held);
      self.vertices.truncate(held);

      return Ok(());
    }

    let mut sorted: [u16; 3] = face;

    sorted.sort_unstable();

    // `OGF_Face::Equal` compares the vertices in any order.
    if !self.faces.insert(sorted) {
      return Ok(());
    }

    self.visual.faces.push(face);

    if self.fast_path == GeometryFastPath::Joined {
      self.add_fast_face(corners.map(|corner| corner.position))?;
    }

    Ok(())
  }

  /// Adds a face to the fast path, corners welded within `EPS_L` (`OGF::x_BuildFace`); a degenerate face drops the
  /// vertices it added.
  fn add_fast_face(&mut self, [first, second, third]: [Vector3d; 3]) -> XrfResult {
    let held: usize = self.visual.fast_vertices.len();
    let face: [u16; 3] = [self.weld_fast(first)?, self.weld_fast(second)?, self.weld_fast(third)?];

    if Self::is_degenerate(&face) {
      self.visual.fast_vertices.truncate(held);
      self.fast_vertices.truncate(held);
    } else {
      self.visual.fast_faces.push(face);
    }

    Ok(())
  }

  /// Returns the first vertex similar to `corner`, or adds `corner` (`OGF::_BuildVertex`).
  fn weld(&mut self, corner: GeometryVisualVertex) -> XrfResult<u16> {
    let similar: Option<u32> = self.vertices.find_first(&corner.position, |vertex| {
      Self::is_similar(&self.visual.vertices[vertex as usize], &corner, &self.texel)
    });

    match similar {
      Some(index) => self.get_index(index as usize),
      None => {
        let index: u16 = self.get_index(self.visual.vertices.len())?;

        self.vertices.push(&corner.position);
        self.visual.vertices.push(corner);

        Ok(index)
      }
    }
  }

  /// Returns the first fast path vertex within `EPS_L` of `corner`, or adds `corner` (`OGF::x_BuildVertex`).
  fn weld_fast(&mut self, corner: Vector3d) -> XrfResult<u16> {
    let similar: Option<u32> = self.fast_vertices.find_first(&corner, |vertex| {
      self.visual.fast_vertices[vertex as usize].similar(&corner, EPS_L)
    });

    match similar {
      Some(index) => self.get_index(index as usize),
      None => {
        let index: u16 = self.get_index(self.visual.fast_vertices.len())?;

        self.fast_vertices.push(&corner);
        self.visual.fast_vertices.push(corner);

        Ok(index)
      }
    }
  }

  /// Returns a vertex index as 16 bits, or an error past 65,535 vertices, the most a 16-bit count holds.
  fn get_index(&self, index: usize) -> XrfResult<u16> {
    u16::try_from(index)
      .ok()
      .filter(|index| *index < u16::MAX)
      .ok_or_else(|| {
        XrfError::invalid(format!(
          "A visual of material {} ({}) welds more than 65,535 vertices, past what its 16-bit indices reach",
          self.visual.material, self.visual.shader
        ))
      })
  }

  /// Returns whether two vertices weld (`OGF_Vertex::similar`).
  ///
  /// Position and normal must be strictly within `EPS_L`, the basis within a step, and each coordinate strictly within
  /// a texel. The light is not compared.
  fn is_similar(first: &GeometryVisualVertex, second: &GeometryVisualVertex, texel: &[Vector2d]) -> bool {
    let near = |one: &Vector2d, other: &Vector2d, texel: &Vector2d| {
      (one.x - other.x).abs() < texel.x && (one.y - other.y).abs() < texel.y
    };

    first.position.similar(&second.position, EPS_L)
      && first.normal.similar(&second.normal, EPS_L)
      && first.basis.is_similar(&second.basis)
      && near(&first.texture_coordinate, &second.texture_coordinate, &texel[0])
      && match (first.lightmap_coordinate, second.lightmap_coordinate) {
        (Some(one), Some(other)) => near(&one, &other, &texel[1]),
        _ => true,
      }
  }

  /// Returns whether two corners are the same vertex (`OGF_Face::Degenerate`).
  fn is_degenerate([first, second, third]: &[u16; 3]) -> bool {
    first == second || first == third || second == third
  }
}
