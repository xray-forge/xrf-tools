use xrf_collections::HashSet;
use xrf_error::{XrfError, XrfResult};
use xrf_geometry::SpatialHash;
use xrf_math::{EPS_L, Vector2d, Vector3d};

use crate::geometry::visual::geometry_fast_path::GeometryFastPath;
use crate::geometry::visual::geometry_visual::GeometryVisual;
use crate::geometry::visual::geometry_visual_vertex::GeometryVisualVertex;

/// A visual taking its faces one by one, its vertices and faces hashed so that each corner is welded, and each repeated
/// face found, without scanning those before it. It welds as xrLC's scan does: to the first vertex similar.
pub(crate) struct GeometryVisualBuilder {
  visual: GeometryVisual,
  /// One texel of each coordinate channel's texture, a coordinate weld's reach.
  texel: Vec<Vector2d>,
  fast_path: GeometryFastPath,
  vertices: SpatialHash,
  fast_vertices: SpatialHash,
  /// Each face's vertices sorted, which every winding of it shares.
  faces: HashSet<[u16; 3]>,
}

impl GeometryVisualBuilder {
  /// A builder of `visual`, which holds no geometry yet.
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

  /// The visual of the faces added.
  pub(crate) fn build(self) -> GeometryVisual {
    self.visual
  }

  /// `OGF::_BuildFace`: each corner welded to the first similar vertex ([`Self::is_similar`]) or added. A degenerate
  /// face drops the vertices it added; a repeated one is left out, its vertices kept.
  ///
  /// # Errors
  ///
  /// Returns an error for a 65,536th vertex, past the 16-bit indices, where xrLC wraps onto another vertex; a visual of
  /// at most [`GeometryVisual::FACE_LIMIT`] faces never reaches it.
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

    // `OGF_Face::Equal`: the same three vertices in any order.
    if !self.faces.insert(sorted) {
      return Ok(());
    }

    self.visual.faces.push(face);

    if self.fast_path == GeometryFastPath::Joined {
      self.add_fast_face(corners.map(|corner| corner.position))?;
    }

    Ok(())
  }

  /// `OGF::x_BuildFace`: the corners welded within `EPS_L`, a degenerate face dropping the vertices it added.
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

  /// `OGF::_BuildVertex`.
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

  /// `OGF::x_BuildVertex`: the fast path's vertex within `EPS_L` of `corner`, or `corner` added.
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

  /// A vertex's place as the visual's 16-bit indices hold it: at most 65,535 vertices, the count a 16-bit field holds.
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

  /// `OGF_Vertex::similar`: position and normal within `EPS_L`, the basis within a step, each coordinate within a
  /// texel, all strictly.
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

  /// `OGF_Face::Degenerate`.
  fn is_degenerate([first, second, third]: &[u16; 3]) -> bool {
    first == second || first == third || second == third
  }
}
