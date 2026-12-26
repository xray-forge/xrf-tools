use xrf_collections::HashMap;
use xrf_error::{XrfError, XrfResult};
use xrf_math::Vector3d;

use crate::mesh::editable_face::EditableFace;
use crate::mesh::editable_mesh::EditableMesh;

/// Normals of a mesh as `CEditableMesh::GenerateVNormals` computes them for drawing and for the OGF export.
///
/// A face corner takes the normalised sum of the face normals reachable from its face around its point, crossing only
/// edges soft in both faces whose back-face bits agree. Each face is summed once, in the SDK's order.
#[derive(Clone, Debug, PartialEq)]
pub struct EditableMeshNormals {
  /// Unit normal of each face, `(p1 - p0) × (p2 - p1)` (`Fvector::mknormal`).
  pub faces: Vec<Vector3d>,
  /// Corner normals of each face, in corner order.
  pub corners: Vec<[Vector3d; 3]>,
}

impl EditableMeshNormals {
  /// Length at or below which a summed normal is replaced by the first adjacent face's normal (`EPS_S`).
  const NEGLIGIBLE_LENGTH: f32 = 1e-7;

  /// Computes the normals of `mesh`.
  ///
  /// # Errors
  ///
  /// Returns an error when a face names a point the mesh does not have, or the smoothing words are not one per face.
  pub fn of(mesh: &EditableMesh) -> XrfResult<Self> {
    let point_faces: Vec<Vec<u32>> = mesh.get_point_faces()?;
    let flags: Vec<u32> = Self::get_face_flags(mesh)?;
    let faces: Vec<Vector3d> = mesh
      .faces
      .iter()
      .map(|face| {
        let [first, second, third] = face.corners.map(|corner| mesh.points[corner.point as usize]);

        (&second - &first).cross(&(&third - &second)).normalize_safe()
      })
      .collect();
    let fans: Vec<FanWalk<'_>> = point_faces
      .iter()
      .map(|around| FanWalk::of(&mesh.faces, &flags, around))
      .collect();
    let corners: Vec<[Vector3d; 3]> = mesh
      .faces
      .iter()
      .enumerate()
      .map(|(index, face)| {
        face.corners.map(|corner| {
          let fan: &FanWalk<'_> = &fans[corner.point as usize];
          let start: usize = fan
            .around
            .iter()
            .position(|face| *face as usize == index)
            .expect("a face is around each of its own points");
          let sum: Vector3d = fan.sum_from(start, &faces);
          let length: f32 = sum.length();

          if length > Self::NEGLIGIBLE_LENGTH {
            &sum / length
          } else {
            faces[fan.around[0] as usize]
          }
        })
      })
      .collect();

    Ok(Self { faces, corners })
  }

  /// Returns the smoothing word of each face. A mesh storing none gets `CEditableMesh::LoadMesh`'s default: every edge
  /// soft under the smoothing group mask, every edge hard otherwise.
  fn get_face_flags(mesh: &EditableMesh) -> XrfResult<Vec<u32>> {
    match &mesh.smoothing_groups {
      Some(groups) if groups.len() != mesh.faces.len() => Err(XrfError::invalid(format!(
        "Mesh '{}' holds {} smoothing words for {} faces",
        mesh.name,
        groups.len(),
        mesh.faces.len()
      ))),
      Some(groups) => Ok(groups.clone()),
      None => Ok(vec![
        if mesh.is_smoothing_group_masked() {
          0
        } else {
          EditableMesh::FLAT_FACE_SMOOTHING
        };
        mesh.faces.len()
      ]),
    }
  }

  /// Returns whether edge `edge` is soft in the smoothing word `flags`.
  fn is_soft_edge(flags: u32, edge: usize) -> bool {
    flags & EditableMesh::get_hard_edge_flag(flags, edge) == 0
  }
}

/// Faces around one point and the links between them, shared by every corner there (`itterate_adjacents::RecurseTri`).
struct FanWalk<'a> {
  /// Faces around the point, in adjacency order.
  around: &'a [u32],
  /// For each place in `around`, the places the walk crosses to, ascending and including itself.
  links: Vec<Vec<usize>>,
}

impl<'a> FanWalk<'a> {
  /// Links each face in `around` to itself and to each connected face.
  fn of(faces: &[EditableFace], flags: &[u32], around: &'a [u32]) -> Self {
    let mut by_edge: HashMap<[u32; 2], Vec<usize>> = HashMap::new();

    for (place, face) in around.iter().enumerate() {
      for edge in 0..3 {
        by_edge
          .entry(Self::get_edge(&faces[*face as usize], edge))
          .or_default()
          .push(place);
      }
    }

    let links: Vec<Vec<usize>> = (0..around.len())
      .map(|from| {
        let face: &EditableFace = &faces[around[from] as usize];
        let mut linked: Vec<usize> = (0..3)
          .flat_map(|edge| by_edge[&Self::get_edge(face, edge)].iter().copied())
          .filter(|to| Self::is_connected(faces, flags, around[from] as usize, around[*to] as usize))
          .collect();

        linked.sort_unstable();
        linked.dedup();
        linked
      })
      .collect();

    Self { around, links }
  }

  /// Sums the normals of the faces reached from place `start`, depth first and each once, in the order of the SDK's
  /// recursion. An explicit stack avoids recursing on the thread's.
  fn sum_from(&self, start: usize, face_normals: &[Vector3d]) -> Vector3d {
    let mut is_reached: Vec<bool> = vec![false; self.around.len()];
    let mut sum: Vector3d = Vector3d::ZERO;
    // Each face being walked, and the next of its links.
    let mut stack: Vec<(usize, usize)> = vec![(start, 0)];

    while let Some(top) = stack.last_mut() {
      let (from, next): (usize, usize) = *top;
      let Some(to) = self.links[from].get(next).copied() else {
        stack.pop();
        continue;
      };

      top.1 += 1;

      if !is_reached[to] {
        is_reached[to] = true;
        sum += &face_normals[self.around[to] as usize];
        stack.push((to, 0));
      }
    }

    sum
  }

  /// Returns whether the walk crosses between two faces: they are the same, or share an edge soft in both and their
  /// back-face bits agree.
  fn is_connected(faces: &[EditableFace], flags: &[u32], from_face: usize, to_face: usize) -> bool {
    let Some(shared) = Self::find_shared_edge(&faces[from_face], &faces[to_face]) else {
      return false;
    };
    let (from_flags, to_flags): (u32, u32) = (flags[from_face], flags[to_face]);

    from_face == to_face
      || (from_flags & EditableMesh::BACK_FACE_SMOOTHING_FLAG == to_flags & EditableMesh::BACK_FACE_SMOOTHING_FLAG
        && EditableMeshNormals::is_soft_edge(from_flags, shared.first)
        && EditableMeshNormals::is_soft_edge(to_flags, shared.second))
  }

  /// Returns the points of edge `index`, the lesser first.
  fn get_edge(face: &EditableFace, index: usize) -> [u32; 2] {
    let (start, end): (u32, u32) = (face.corners[index].point, face.corners[(index + 1) % 3].point);

    if start <= end { [start, end] } else { [end, start] }
  }

  /// Finds the first edge of `first` that `second` also has, comparing points (`has_same_edge`).
  fn find_shared_edge(first: &EditableFace, second: &EditableFace) -> Option<SharedEdge> {
    (0..3).find_map(|own| {
      (0..3)
        .find(|other| Self::get_edge(first, own) == Self::get_edge(second, *other))
        .map(|other| SharedEdge {
          first: own,
          second: other,
        })
    })
  }
}

/// Edge shared by two faces, as its index in each.
struct SharedEdge {
  first: usize,
  second: usize,
}
