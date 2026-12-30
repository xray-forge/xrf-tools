use xrf_math::{Aabb, Vector3d};

use crate::geometry::mesh::geometry_face::GeometryFace;

/// A level's static geometry before xrLC splits it by material: `build.prj`'s vertices, welded, and its faces.
///
/// The steps run in `CBuild::Run`'s order: [`Self::load`], [`Self::optimize`], [`Self::tessellate`], then
/// `GeometryNormals::of`. Later steps depend on the face order, which is xrLC's: removing a face keeps the order of the
/// others, and an added one goes last.
#[derive(Clone, Debug, PartialEq)]
pub struct GeometryMesh {
  pub vertices: Vec<Vector3d>,
  pub faces: Vec<GeometryFace>,
  /// Box around every `build.prj` vertex, used or not, which the weld's grid covers (`scene_bb`).
  pub bounds: Aabb,
}

impl GeometryMesh {
  /// Returns the faces around each vertex in face order.
  ///
  /// They are `m_adjacents`, which xrLC sorts by face address, its creation order.
  pub fn get_faces_around_vertices(&self) -> Vec<Vec<u32>> {
    let mut around: Vec<Vec<u32>> = vec![Vec::new(); self.vertices.len()];

    for (index, face) in self.faces.iter().enumerate() {
      for vertex in face.vertices {
        let faces: &mut Vec<u32> = &mut around[vertex as usize];
        let index: u32 = index as u32;

        // A face that holds a vertex twice is listed once, as in `prep_add`.
        if faces.last() != Some(&index) {
          faces.push(index);
        }
      }
    }

    around
  }
}
