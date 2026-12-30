use xrf_math::{EPS_S, Vector3d};

use crate::geometry::mesh::geometry_face::GeometryFace;
use crate::geometry::mesh::geometry_mesh::GeometryMesh;

/// A mesh's vertices split by smoothing, each with its normal (`CBuild::CalcNormals`).
///
/// Each vertex's faces are grouped depth first through edges both faces call soft, fronts only with fronts
/// (`do_connect_faces_by_faces_edge_flags`). Each group gets its own vertex, whose normal is the normalised sum of its
/// faces' normals in the order the group took them (`normalFromAdj`).
#[derive(Clone, Debug, PartialEq)]
pub struct GeometryNormals {
  /// Position of each vertex, that of the mesh vertex it was split from.
  pub positions: Vec<Vector3d>,
  pub normals: Vec<Vector3d>,
  /// Split vertices of each mesh face, in face order.
  pub faces: Vec<[u32; 3]>,
}

impl GeometryNormals {
  /// Splits the vertices of `mesh` by smoothing and computes their normals.
  ///
  /// Vertices are taken in order. A split stops its groups' faces sharing an edge through that vertex, so it affects
  /// how later vertices are grouped, as in xrLC.
  pub fn of(mesh: &GeometryMesh) -> Self {
    let face_normals: Vec<Vector3d> = mesh
      .faces
      .iter()
      .map(|face| Self::get_face_normal(&face.get_corners(&mesh.vertices)))
      .collect();
    let around: Vec<Vec<u32>> = mesh.get_faces_around_vertices();
    let first_split: u32 = mesh.vertices.len() as u32;
    let mut corners: Vec<[u32; 3]> = mesh.faces.iter().map(|face| face.vertices).collect();
    let mut positions: Vec<Vector3d> = Vec::with_capacity(mesh.vertices.len());
    let mut normals: Vec<Vector3d> = Vec::with_capacity(mesh.vertices.len());

    // Reused across vertices to avoid allocating for each.
    let mut scratch: NormalsScratch = NormalsScratch::default();

    for (vertex, faces) in around.iter().enumerate() {
      scratch.remaining.clear();
      scratch.remaining.extend_from_slice(faces);

      while !scratch.remaining.is_empty() {
        Self::find_group(&mesh.faces, &corners, &mut scratch);

        let NormalsScratch { remaining, group, .. } = &mut scratch;
        let split: u32 = first_split + positions.len() as u32;
        let mut sum: Vector3d = Vector3d::ZERO;

        for face in group.iter() {
          sum = &sum + &face_normals[*face as usize];

          for corner in &mut corners[*face as usize] {
            if *corner == vertex as u32 {
              *corner = split;
            }
          }
        }

        positions.push(mesh.vertices[vertex]);
        normals.push(sum.exact_normalize());
        remaining.retain(|face| !group.contains(face));
      }
    }

    Self {
      positions,
      normals,
      faces: corners
        .into_iter()
        .map(|face| face.map(|corner| corner - first_split))
        .collect(),
    }
  }

  /// Fills `scratch.group` with the group grown from the first of `scratch.remaining`, in the order it takes faces
  /// (`RecurseTri`).
  ///
  /// Edges are compared by the vertices `corners` holds now.
  fn find_group(all: &[GeometryFace], corners: &[[u32; 3]], scratch: &mut NormalsScratch) {
    let NormalsScratch {
      remaining: faces,
      is_taken,
      group,
      calls,
    } = scratch;

    is_taken.clear();
    is_taken.resize(faces.len(), false);
    group.clear();
    calls.clear();
    calls.push((0, 0));

    while let Some((start, next)) = calls.last_mut() {
      let (start, test) = (*start, *next);

      if test == faces.len() {
        calls.pop();
        continue;
      }

      *next += 1;

      if is_taken[test] {
        continue;
      }

      let (from, to) = (faces[start] as usize, faces[test] as usize);
      let Some([own, other]) = Self::get_shared_edge(&corners[from], &corners[to]) else {
        continue;
      };
      let (from, to) = (&all[from], &all[to]);

      if start == test || (from.is_back_face() == to.is_back_face() && from.is_soft_edge(own) && to.is_soft_edge(other))
      {
        is_taken[test] = true;
        group.push(faces[test]);
        calls.push((test, 0));
      }
    }
  }

  /// Returns the first edge `first` shares with `second` by vertices, as each face numbers it (`has_same_edge`).
  fn get_shared_edge(first: &[u32; 3], second: &[u32; 3]) -> Option<[usize; 2]> {
    let ends = |face: &[u32; 3]| -> [[u32; 2]; 3] {
      GeometryFace::EDGES.map(|edge| {
        let [a, b] = edge.map(|corner| face[corner]);

        if a > b { [b, a] } else { [a, b] }
      })
    };
    let (own_ends, other_ends): ([[u32; 2]; 3], [[u32; 2]; 3]) = (ends(first), ends(second));

    (0..3).find_map(|own| {
      (0..3)
        .find(|other| own_ends[own] == other_ends[*other])
        .map(|other| [own, other])
    })
  }

  /// Returns a face's normal: `(v1 - v0) × (v2 - v1)` divided by its length and normalised again (`Face::CalcNormal`).
  ///
  /// A product shorter than `EPS_S` is normalised in double precision instead.
  pub fn get_face_normal([a, b, c]: &[Vector3d; 3]) -> Vector3d {
    let along: Vector3d = b - a;
    let across: Vector3d = c - b;
    let cross: Vector3d = along.cross(&across);
    let length: f32 = (cross.x * cross.x + cross.y * cross.y + cross.z * cross.z).sqrt();

    if length < EPS_S {
      return cross.exact_normalize();
    }

    Vector3d::new(cross.x / length, cross.y / length, cross.z / length).normalize()
  }
}

/// Buffers for grouping one vertex's faces, reused from vertex to vertex.
#[derive(Default)]
struct NormalsScratch {
  /// Faces of the vertex that are in no group yet.
  remaining: Vec<u32>,
  /// Whether the current group has taken each of `remaining`.
  is_taken: Vec<bool>,
  /// Current group, in the order it took its faces.
  group: Vec<u32>,
  /// Open calls of the recursion: the face each grows from, and the next face it tests.
  calls: Vec<(usize, usize)>,
}
