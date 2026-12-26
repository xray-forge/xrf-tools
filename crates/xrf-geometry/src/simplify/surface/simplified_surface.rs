use xrf_collections::HashMap;
use xrf_math::glam::{Vec2, Vec3};

use crate::mesh::mesh::Mesh;
use crate::mesh::mesh_vertex::MeshVertex;
use crate::simplify::surface::surface_edge::SurfaceEdge;

/// A mesh's faces during its collapses, over its points. Every vertex at one position is one point, so the surface
/// continues across a texture seam or a crease, and the two sides of a sheet meet.
///
/// Each lost vertex is filed under the face that stands in for it.
pub(crate) struct SimplifiedSurface<'a> {
  vertices: &'a [MeshVertex],
  /// Position of each point, and point of each vertex.
  positions: Vec<Vec3>,
  points: Vec<u32>,
  /// Whether each point lay on an open edge of the whole mesh.
  is_rim: Vec<bool>,
  /// Length of a texture unit on the whole surface around each vertex.
  texture_scales: Vec<f32>,
  /// Current faces; `is_drawn` is false for one collapsed away.
  faces: Vec<[u16; 3]>,
  is_drawn: Vec<bool>,
  /// The drawn faces around each point.
  point_faces: Vec<Vec<u32>>,
  /// First lost vertex each face stands in for, then for each lost vertex the next one of its face.
  first_lost: Vec<Option<u16>>,
  next_lost: Vec<Option<u16>>,
}

impl<'a> SimplifiedSurface<'a> {
  /// Capacity for the faces around a point, more than most have.
  const USUAL_FACES_AROUND: usize = 8;

  /// Creates the surface of `mesh`, without the faces that have two corners at one position, which draw nothing.
  pub(crate) fn of(mesh: &'a Mesh<u16>) -> Self {
    let vertices: &[MeshVertex] = &mesh.vertices;
    let mut positions: Vec<Vec3> = Vec::with_capacity(vertices.len());
    let mut point_of_position: HashMap<[u32; 3], u32> = HashMap::with_capacity(vertices.len());
    let points: Vec<u32> = vertices
      .iter()
      .map(|vertex| {
        // Adding zero makes minus zero equal to zero.
        let position: Vec3 = Vec3::from(vertex.position) + Vec3::ZERO;

        *point_of_position
          .entry(position.to_array().map(f32::to_bits))
          .or_insert_with(|| {
            positions.push(position);

            (positions.len() - 1) as u32
          })
      })
      .collect();
    let faces: Vec<[u16; 3]> = mesh
      .faces
      .iter()
      .filter(|face| {
        let [a, b, c] = face.map(|vertex| points[usize::from(vertex)]);

        a != b && b != c && a != c
      })
      .copied()
      .collect();
    let mut point_faces: Vec<Vec<u32>> = Vec::new();

    point_faces.resize_with(positions.len(), || Vec::with_capacity(Self::USUAL_FACES_AROUND));

    for (index, face) in faces.iter().enumerate() {
      for vertex in face {
        point_faces[points[usize::from(*vertex)] as usize].push(index as u32);
      }
    }

    let mut surface: Self = Self {
      vertices,
      is_rim: vec![false; positions.len()],
      positions,
      points,
      texture_scales: Self::get_texture_scales(vertices, &faces),
      is_drawn: vec![true; faces.len()],
      first_lost: vec![None; faces.len()],
      next_lost: vec![None; vertices.len()],
      faces,
      point_faces,
    };
    let mut edges: Vec<SurfaceEdge> = Vec::new();

    for point in 0..surface.positions.len() {
      surface.gather_edges_into(&mut edges, point as u32);
      surface.is_rim[point] = edges.iter().any(|edge| edge.is_open);
    }

    surface
  }

  pub(crate) fn get_points_count(&self) -> usize {
    self.positions.len()
  }

  pub(crate) fn get_position(&self, point: u32) -> Vec3 {
    self.positions[point as usize]
  }

  /// Returns whether `point` lay on an open edge of the whole mesh.
  pub(crate) fn is_rim(&self, point: u32) -> bool {
    self.is_rim[point as usize]
  }

  pub(crate) fn get_vertex(&self, vertex: u16) -> &'a MeshVertex {
    &self.vertices[usize::from(vertex)]
  }

  /// Returns the point of `vertex`.
  pub(crate) fn get_point(&self, vertex: u16) -> u32 {
    self.points[usize::from(vertex)]
  }

  /// Returns the length of a texture unit on the whole surface around `vertex`.
  pub(crate) fn get_texture_scale(&self, vertex: u16) -> f32 {
    self.texture_scales[usize::from(vertex)]
  }

  /// Returns the vertices at the corners of `face`.
  pub(crate) fn get_corners(&self, face: u32) -> [u16; 3] {
    self.faces[face as usize]
  }

  /// Returns the points at the corners of `face`.
  pub(crate) fn get_points(&self, face: u32) -> [u32; 3] {
    self.get_corners(face).map(|vertex| self.get_point(vertex))
  }

  /// Returns the corner of `face` at `point`.
  pub(crate) fn find_corner_at(&self, face: u32, point: u32) -> Option<u16> {
    self
      .get_corners(face)
      .into_iter()
      .find(|vertex| self.get_point(*vertex) == point)
  }

  /// Returns the drawn faces around `point`.
  pub(crate) fn get_faces_around(&self, point: u32) -> &[u32] {
    &self.point_faces[point as usize]
  }

  /// Lists every drawn face, over the mesh's own vertices.
  pub(crate) fn list_faces(&self) -> impl Iterator<Item = [u16; 3]> + '_ {
    self
      .faces
      .iter()
      .zip(&self.is_drawn)
      .filter(|(_, is_drawn)| **is_drawn)
      .map(|(face, _)| *face)
  }

  /// Fills `edges` with those at `point`.
  pub(crate) fn gather_edges_into(&self, edges: &mut Vec<SurfaceEdge>, point: u32) {
    let faces = self.get_faces_around(point).iter().map(|face| self.get_points(*face));

    SurfaceEdge::gather_into(edges, faces, point);
  }

  /// Returns whether the surface ends at the edge between `point` and `neighbour`.
  pub(crate) fn is_open_edge(&self, point: u32, neighbour: u32) -> bool {
    let faces = self.get_faces_around(point).iter().map(|face| self.get_points(*face));

    SurfaceEdge::is_open_among(faces, point, neighbour)
  }

  /// Lists the lost vertices `face` stands in for.
  pub(crate) fn list_lost(&self, face: u32) -> impl Iterator<Item = u16> + '_ {
    std::iter::successors(self.first_lost[face as usize], |vertex| {
      self.next_lost[usize::from(*vertex)]
    })
  }

  /// Files the lost `vertex` under `face`, which stands in for it.
  pub(crate) fn file_lost(&mut self, face: u32, vertex: u16) {
    self.next_lost[usize::from(vertex)] = self.first_lost[face as usize].replace(vertex);
  }

  /// Removes `face` from the surface, with the lost vertices filed under it.
  pub(crate) fn remove_face(&mut self, face: u32) {
    self.is_drawn[face as usize] = false;
    self.first_lost[face as usize] = None;

    for point in self.get_points(face) {
      self.point_faces[point as usize].retain(|other| *other != face);
    }
  }

  /// Gives `face` new `corners`, one of them now at `point`, and clears the lost vertices filed under it.
  pub(crate) fn move_face(&mut self, face: u32, corners: [u16; 3], point: u32) {
    self.faces[face as usize] = corners;
    self.first_lost[face as usize] = None;
    self.point_faces[point as usize].push(face);
  }

  /// Clears the list of faces around `point`, where none has a corner any more.
  pub(crate) fn clear_point(&mut self, point: u32) {
    self.point_faces[point as usize].clear();
  }

  /// Returns the length of a texture unit around each vertex: the root of its faces' area over the area they take of
  /// the texture, or zero where they take none.
  fn get_texture_scales(vertices: &[MeshVertex], faces: &[[u16; 3]]) -> Vec<f32> {
    // Area the faces around each vertex cover, on the surface and in the texture.
    let mut covered: Vec<Vec2> = vec![Vec2::ZERO; vertices.len()];

    for face in faces {
      let corners: [&MeshVertex; 3] = face.map(|vertex| &vertices[usize::from(vertex)]);
      let [a, b, c]: [Vec3; 3] = corners.map(|corner| Vec3::from(corner.position));
      let [ta, tb, tc]: [Vec2; 3] = corners.map(|corner| Vec2::from(corner.texture_coordinate));
      let areas: Vec2 = Vec2::new((b - a).cross(c - a).length(), (tb - ta).perp_dot(tc - ta).abs());

      for vertex in face {
        covered[usize::from(*vertex)] += areas;
      }
    }

    covered
      .into_iter()
      .map(|areas| if areas.y > 0.0 { (areas.x / areas.y).sqrt() } else { 0.0 })
      .collect()
  }
}
