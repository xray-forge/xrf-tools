use xray_editable_object::{EditableMesh, EditableMeshCorner, EditableMeshCorners, EditableVMapKind};
use xrf_error::{XrfError, XrfResult};
use xrf_geometry::MeshVertex;
use xrf_math::{Vector2d, Vector3d};

/// Face corner as `CExportObjectOGF::PrepareMESH` sets its vertex.
///
/// It holds the point, the normal (see [`EditableMeshCorners`]) and the first texture coordinate named by its vertex
/// map reference.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct RigidCorner {
  pub(crate) position: Vector3d,
  pub(crate) normal: Vector3d,
  pub(crate) texture_coordinate: Vector2d,
}

impl RigidCorner {
  /// Reads the corners of each face of `mesh`.
  ///
  /// # Errors
  ///
  /// Returns an error where [`EditableMeshCorners`] refuses the mesh, for a reference naming no UV map, which the
  /// export asserts against, or for a UV entry of too few values.
  pub(crate) fn of_mesh(mesh: &EditableMesh) -> XrfResult<Vec<[Self; 3]>> {
    EditableMeshCorners::of(mesh)?.read_faces(|corner| Self::of_corner(corner, &mesh.name))
  }

  /// Returns the vertex of the corner before packing, following no bone.
  ///
  /// The tangent and binormal are the initial ones of `SOGFVert` until the tangent pass.
  pub(crate) fn to_vertex(&self) -> MeshVertex {
    MeshVertex {
      position: self.position,
      normal: self.normal,
      tangent: Vector3d::ZERO,
      binormal: Vector3d::ZERO,
      texture_coordinate: self.texture_coordinate,
      bones: Vec::new(),
    }
  }

  /// Reads the corner with the first UV entry named by its reference, past any other kind of entry.
  fn of_corner(corner: EditableMeshCorner<'_>, mesh_name: &str) -> XrfResult<Self> {
    let entry = corner
      .entries
      .iter()
      .find(|entry| entry.vmap.kind == EditableVMapKind::Uv)
      .ok_or_else(|| XrfError::invalid(format!("A face corner of mesh '{mesh_name}' refers to no UV map")))?;
    let texture_coordinate: Vector2d = match entry.values {
      [u, v, ..] => Vector2d::new(*u, *v),
      _ => {
        return Err(XrfError::invalid(format!(
          "Vertex map '{}' holds {} values an entry, too few for a UV map",
          entry.vmap.name, entry.vmap.dimension
        )));
      }
    };

    Ok(Self {
      position: corner.position,
      normal: corner.normal,
      texture_coordinate,
    })
  }
}
