use xrf_geometry::{ProgressiveMesh, ProgressivePoint, ProgressiveWindow};
use xrf_math::{Vector2d, Vector3d};

use crate::geometry::visual::geometry_visual_light::GeometryVisualLight;
use crate::geometry::visual::geometry_visual_vertex::GeometryVisualVertex;

/// One visual as xrLC builds it from a split (`Flex2OGF`): its dress, its welded vertices and faces, and the fast
/// path's positions for an opaque surface.
#[derive(Clone, Debug, PartialEq)]
pub struct GeometryVisual {
  /// The `build.prj` material of its faces.
  pub material: u16,
  pub sector: u16,
  /// Its textures as the shader table names them: the base, then `lmap#N_1` and `lmap#N_2`, or the base's `_lm`.
  pub textures: Vec<String>,
  /// Its shader table entry, `<render shader>/<texture>,<texture>...` (`OGF::Save`).
  pub shader: String,
  pub light: GeometryVisualLight,
  pub vertices: Vec<GeometryVisualVertex>,
  pub faces: Vec<[u16; 3]>,
  /// The fast path's positions and faces (`fast_path_data`), empty for a surface with alpha.
  pub fast_vertices: Vec<Vector3d>,
  pub fast_faces: Vec<[u16; 3]>,
  /// A progressive visual's windows over its faces, and over its fast path's where it has one; none for a static one.
  pub windows: Option<Vec<ProgressiveWindow>>,
  pub fast_windows: Option<Vec<ProgressiveWindow>>,
}

impl GeometryVisual {
  /// The most faces a visual is built from: were none of their corners welded, their vertices would still be within
  /// 16-bit indices.
  pub const FACE_LIMIT: usize = u16::MAX as usize / 3;

  /// Fewer faces than this are not worth making progressive (`c_PM_FaceLimit`).
  pub const PROGRESSIVE_FACE_LIMIT: usize = 128;

  /// The share of a static visual's vertices its windows must step through for it to be made progressive
  /// (`c_PM_MetricLimit_static`).
  pub const STATIC_METRIC_LIMIT: f32 = 0.10;

  /// The same for a multi-use model's visual (`c_PM_MetricLimit_mu`).
  pub const MODEL_METRIC_LIMIT: f32 = 0.05;

  /// A visual of no geometry yet.
  pub fn new(material: u16, sector: u16, textures: Vec<String>, shader: String, light: GeometryVisualLight) -> Self {
    Self {
      material,
      sector,
      textures,
      shader,
      light,
      vertices: Vec::new(),
      faces: Vec::new(),
      fast_vertices: Vec::new(),
      fast_faces: Vec::new(),
      windows: None,
      fast_windows: None,
    }
  }

  /// `OGF::MakeProgressive`: a visual of [`Self::PROGRESSIVE_FACE_LIMIT`] faces or more made progressive
  /// ([`ProgressiveMesh`]) where its windows step through at least `metric_limit` of its vertices. Its fast path
  /// follows over positions alone, with no limit; where that fails, the visual stays as it was.
  pub fn make_progressive(&mut self, metric_limit: f32) {
    if self.faces.len() < Self::PROGRESSIVE_FACE_LIMIT {
      return;
    }

    let points: Vec<ProgressivePoint> = self
      .vertices
      .iter()
      .map(|vertex| ProgressivePoint {
        position: vertex.position,
        coordinate: vertex.texture_coordinate,
      })
      .collect();
    let Some(mesh) = ProgressiveMesh::build(&points, &self.faces) else {
      return;
    };

    if (mesh.windows.len() as f32 / self.vertices.len() as f32) < metric_limit {
      return;
    }

    let fast: Option<ProgressiveMesh> = if self.fast_vertices.is_empty() || self.fast_faces.is_empty() {
      None
    } else {
      let points: Vec<ProgressivePoint> = self
        .fast_vertices
        .iter()
        .map(|position| ProgressivePoint {
          position: *position,
          coordinate: Vector2d::new(0.0, 0.0),
        })
        .collect();

      match ProgressiveMesh::build(&points, &self.fast_faces) {
        Some(fast) => Some(fast),
        None => return,
      }
    };

    self.vertices = Self::permute(std::mem::take(&mut self.vertices), &mesh.permutation);
    self.faces = mesh.faces;
    self.windows = Some(mesh.windows);

    if let Some(fast) = fast {
      self.fast_vertices = Self::permute(std::mem::take(&mut self.fast_vertices), &fast.permutation);
      self.fast_faces = fast.faces;
      self.fast_windows = Some(fast.windows);
    }
  }

  /// Its triangles at full detail: a progressive visual's index buffer holds every level's run.
  pub fn get_triangle_count(&self) -> usize {
    self
      .windows
      .as_ref()
      .and_then(|windows| windows.first())
      .map_or(self.faces.len(), |window| usize::from(window.triangles))
  }

  /// `vertices` each moved to the place `permutation` gives it.
  fn permute<V: Copy>(vertices: Vec<V>, permutation: &[u16]) -> Vec<V> {
    let mut placed: Vec<Option<V>> = vec![None; vertices.len()];

    for (vertex, place) in vertices.into_iter().zip(permutation) {
      placed[usize::from(*place)] = Some(vertex);
    }

    placed.into_iter().flatten().collect()
  }

  /// `OGF::Optimize` for a compiler shader that optimizes coordinates: each group of faces joined by shared vertices
  /// (`OGF::adjacent_select`) has its base coordinates moved by the whole tiles nearest the middle of their span. The
  /// span's upper end starts from the smallest positive float, as xrLC's does.
  pub fn shift_texture_coordinates(&mut self) {
    // Each vertex points at one of its group nearer the first, which points at itself.
    let mut links: Vec<u16> = (0..self.vertices.len()).map(|vertex| vertex as u16).collect();
    let mut is_used: Vec<bool> = vec![false; self.vertices.len()];

    for face in &self.faces {
      for vertex in face {
        let (own, other): (u16, u16) = (
          Self::find_first(&mut links, face[0]),
          Self::find_first(&mut links, *vertex),
        );

        links[usize::from(own.max(other))] = own.min(other);
        is_used[usize::from(*vertex)] = true;
      }
    }

    // Each group's span, by its first vertex.
    let mut spans: Vec<(Vector2d, Vector2d)> = vec![
      (
        Vector2d::new(f32::MAX, f32::MAX),
        Vector2d::new(f32::MIN_POSITIVE, f32::MIN_POSITIVE)
      );
      self.vertices.len()
    ];

    for (index, vertex) in self.vertices.iter().enumerate().filter(|(index, _)| is_used[*index]) {
      let coordinate: Vector2d = vertex.texture_coordinate;
      let (low, high) = &mut spans[usize::from(Self::find_first(&mut links, index as u16))];

      *low = Vector2d::new(low.x.min(coordinate.x), low.y.min(coordinate.y));
      *high = Vector2d::new(high.x.max(coordinate.x), high.y.max(coordinate.y));
    }

    for (index, vertex) in self
      .vertices
      .iter_mut()
      .enumerate()
      .filter(|(index, _)| is_used[*index])
    {
      let (low, high) = spans[usize::from(Self::find_first(&mut links, index as u16))];
      let shift: Vector2d = Vector2d::new(
        ((high.x - low.x) / 2.0 + low.x).floor(),
        ((high.y - low.y) / 2.0 + low.y).floor(),
      );
      let coordinate: &mut Vector2d = &mut vertex.texture_coordinate;

      *coordinate = Vector2d::new(coordinate.x - shift.x, coordinate.y - shift.y);
    }
  }

  /// The first vertex of `vertex`'s group, the way there shortened for the next to walk it.
  fn find_first(links: &mut [u16], mut vertex: u16) -> u16 {
    while links[usize::from(vertex)] != vertex {
      let next: u16 = links[usize::from(links[usize::from(vertex)])];

      links[usize::from(vertex)] = next;
      vertex = next;
    }

    vertex
  }
}
