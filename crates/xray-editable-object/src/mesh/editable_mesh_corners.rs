use std::borrow::Cow;

use xrf_error::{XrfError, XrfResult};
use xrf_math::Vector3d;

use crate::mesh::editable_face_corner::EditableFaceCorner;
use crate::mesh::editable_mesh::EditableMesh;
use crate::mesh::editable_mesh_corner::EditableMeshCorner;
use crate::mesh::editable_mesh_normals::EditableMeshNormals;
use crate::mesh::vmap::editable_vmap::EditableVMap;
use crate::mesh::vmap::editable_vmap_entry::EditableVMapEntry;

/// Face corners of a mesh as the editors' exports read them (`CEditableMesh::GenerateSVertices` and `PrepareMESH`),
/// with every stored index checked.
///
/// A corner takes the normal the mesh stores, or else the SDK's from the smoothing ([`EditableMeshNormals`]). The
/// editors ignore stored normals, so an object carrying them exports differently there.
pub struct EditableMeshCorners<'a> {
  mesh: &'a EditableMesh,
  vmaps: &'a [EditableVMap],
  normals: Cow<'a, [[Vector3d; 3]]>,
}

impl<'a> EditableMeshCorners<'a> {
  /// Creates the corners of `mesh`.
  ///
  /// # Errors
  ///
  /// Returns an error when the stored normals are not one triple per face, or [`EditableMeshNormals::of`] fails.
  pub fn of(mesh: &'a EditableMesh) -> XrfResult<Self> {
    let normals: Cow<'a, [[Vector3d; 3]]> = match &mesh.corner_normals {
      Some(stored) if stored.len() == mesh.faces.len() => Cow::Borrowed(stored),
      Some(stored) => {
        return Err(XrfError::invalid(format!(
          "Mesh '{}' stores {} corner normal triples for {} faces",
          mesh.name,
          stored.len(),
          mesh.faces.len()
        )));
      }
      None => Cow::Owned(EditableMeshNormals::of(mesh)?.corners),
    };

    Ok(Self {
      mesh,
      vmaps: mesh.vmaps.as_deref().unwrap_or_default(),
      normals,
    })
  }

  /// Creates the corners of `mesh` with zero normals, skipping the smoothing, for an export such as `EDetail::Update`
  /// that reads none.
  pub fn without_normals(mesh: &'a EditableMesh) -> Self {
    Self {
      mesh,
      vmaps: mesh.vmaps.as_deref().unwrap_or_default(),
      normals: Cow::Owned(vec![[Vector3d::ZERO; 3]; mesh.faces.len()]),
    }
  }

  /// Converts the three corners of each face with `read`.
  ///
  /// # Errors
  ///
  /// Returns an error when a face names a point or a reference the mesh does not have, a reference names a vertex map
  /// or an entry it does not have, or `read` fails.
  pub fn read_faces<T>(&self, read: impl Fn(EditableMeshCorner<'a>) -> XrfResult<T>) -> XrfResult<Vec<[T; 3]>> {
    self
      .mesh
      .faces
      .iter()
      .zip(self.normals.iter())
      .map(|(face, normals)| {
        Ok([
          read(self.get_corner(&face.corners[0], normals[0])?)?,
          read(self.get_corner(&face.corners[1], normals[1])?)?,
          read(self.get_corner(&face.corners[2], normals[2])?)?,
        ])
      })
      .collect()
  }

  fn get_corner(&self, corner: &EditableFaceCorner, normal: Vector3d) -> XrfResult<EditableMeshCorner<'a>> {
    let mesh: &'a EditableMesh = self.mesh;
    let position: Vector3d = *mesh
      .points
      .get(corner.point as usize)
      .ok_or_else(|| XrfError::invalid(format!("Mesh '{}' names point {}", mesh.name, corner.point)))?;
    let reference = mesh
      .vmap_references
      .get(corner.vmap_reference as usize)
      .ok_or_else(|| {
        XrfError::invalid(format!(
          "Mesh '{}' names vertex map reference {}",
          mesh.name, corner.vmap_reference
        ))
      })?;
    let entries: Vec<EditableVMapEntry<'a>> = reference
      .points
      .iter()
      .map(|entry| {
        let vmap: &'a EditableVMap = self
          .vmaps
          .get(entry.vmap as usize)
          .ok_or_else(|| XrfError::invalid(format!("Mesh '{}' names vertex map {}", mesh.name, entry.vmap)))?;
        let values: &'a [f32] = vmap.get_entry(entry.index as usize).ok_or_else(|| {
          XrfError::invalid(format!(
            "Mesh '{}' names entry {} of vertex map '{}'",
            mesh.name, entry.index, vmap.name
          ))
        })?;

        Ok(EditableVMapEntry { vmap, values })
      })
      .collect::<XrfResult<_>>()?;

    Ok(EditableMeshCorner {
      position,
      normal,
      entries,
    })
  }
}
