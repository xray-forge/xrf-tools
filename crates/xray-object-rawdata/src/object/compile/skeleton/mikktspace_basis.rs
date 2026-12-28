use bevy_mikktspace::{Geometry, TangentSpace, generate_tangents};
use xrf_collections::HashMap;
use xrf_error::{XrfError, XrfResult};
use xrf_geometry::{Mesh, MeshVertex, TangentBasis, TangentDirections};
use xrf_math::Vector3d;

/// Generates MikkTSpace tangents and binormals for a split, the basis of Blender and `blender-xray`, in place of
/// [`TangentBasis`].
///
/// The binormal is `sign · (normal × tangent)`, along `v` as in the export. The OGF's `v` runs opposite to Blender's,
/// so this is the negated bitangent stored by `blender-xray`. A corner without a MikkTSpace basis, on a degenerate face
/// with no neighbour, takes one built from its normal.
pub(crate) struct MikkTSpaceBasis;

/// Split as read by [`Geometry`], with the basis given to each face corner.
struct SplitGeometry<'a> {
  vertices: &'a [MeshVertex],
  faces: &'a [[u32; 3]],
  bases: Vec<[Option<TangentDirections>; 3]>,
}

impl SplitGeometry<'_> {
  fn vertex(&self, face: usize, corner: usize) -> &MeshVertex {
    &self.vertices[self.faces[face][corner] as usize]
  }
}

impl Geometry for SplitGeometry<'_> {
  fn num_faces(&self) -> usize {
    self.faces.len()
  }

  fn num_vertices_of_face(&self, _face: usize) -> usize {
    3
  }

  fn position(&self, face: usize, vert: usize) -> [f32; 3] {
    self.vertex(face, vert).position.to_array()
  }

  fn normal(&self, face: usize, vert: usize) -> [f32; 3] {
    self.vertex(face, vert).normal.to_array()
  }

  fn tex_coord(&self, face: usize, vert: usize) -> [f32; 2] {
    let coordinate = &self.vertex(face, vert).texture_coordinate;

    [coordinate.x, coordinate.y]
  }

  fn set_tangent(&mut self, tangent_space: Option<TangentSpace>, face: usize, vert: usize) {
    let normal: Vector3d = self.vertex(face, vert).normal;

    self.bases[face][vert] = tangent_space.map(|space| {
      let [x, y, z, sign] = space.tangent_encoded();
      let tangent: Vector3d = Vector3d::new(x, y, z);

      TangentDirections {
        tangent,
        binormal: &normal.cross(&tangent) * sign,
      }
    });
  }
}

impl MikkTSpaceBasis {
  /// Generates the tangents and binormals of `mesh`.
  ///
  /// Vertices are split where the bases of their corners differ and ordered by first use, and texture coordinates are
  /// moved by whole tiles.
  ///
  /// # Errors
  ///
  /// Returns an error when a face names a vertex the split lacks, or the split outgrows 32-bit indices.
  pub(crate) fn generate(Mesh { vertices, faces }: Mesh<u32>) -> XrfResult<Mesh<u32>> {
    if faces.iter().flatten().any(|index| *index as usize >= vertices.len()) {
      return Err(XrfError::invalid(
        "A skeleton split face names a vertex the split lacks",
      ));
    }

    let mut geometry: SplitGeometry<'_> = SplitGeometry {
      vertices: &vertices,
      faces: &faces,
      bases: vec![[None; 3]; faces.len()],
    };

    generate_tangents(&mut geometry)
      .map_err(|_| XrfError::invalid("MikkTSpace gives a skeleton split no tangent space"))?;

    let bases: Vec<[Option<TangentDirections>; 3]> = geometry.bases;
    let mut ordered: Vec<MeshVertex> = Vec::with_capacity(vertices.len());
    let mut index_of: HashMap<(u32, [u32; 6]), u32> = HashMap::with_capacity(vertices.len());
    let mut renumbered: Vec<[u32; 3]> = Vec::with_capacity(faces.len());

    for (face, face_bases) in faces.iter().zip(bases) {
      let mut indices: [u32; 3] = [0; 3];

      for ((slot, source), basis) in indices.iter_mut().zip(face).zip(face_bases) {
        let vertex: &MeshVertex = &vertices[*source as usize];
        let TangentDirections { tangent, binormal } =
          basis.unwrap_or_else(|| TangentDirections::of_normal(&vertex.normal));
        let bits: [u32; 6] = [tangent.x, tangent.y, tangent.z, binormal.x, binormal.y, binormal.z].map(f32::to_bits);

        *slot = match index_of.get(&(*source, bits)) {
          Some(index) => *index,
          None => {
            let index: u32 = u32::try_from(ordered.len())
              .map_err(|_| XrfError::invalid("A skeleton split outgrows 32-bit indices once its tangents split it"))?;

            ordered.push(MeshVertex {
              tangent,
              binormal,
              ..vertex.clone()
            });
            index_of.insert((*source, bits), index);

            index
          }
        };
      }

      renumbered.push(indices);
    }

    TangentBasis::shift_texture_coordinates(&mut ordered);

    Ok(Mesh {
      vertices: ordered,
      faces: renumbered,
    })
  }
}
