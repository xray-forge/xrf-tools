use xray_editable_object::{EditableMesh, EditableSurface};
use xrf_error::{XrfError, XrfResult};

/// Faces of one surface of a mesh, in export order.
pub(crate) struct MeshSurfaceFaces<'a> {
  /// Index of the surface among the object's surfaces.
  pub(crate) index: usize,
  pub(crate) surface: &'a EditableSurface,
  /// Indices of the faces in the mesh.
  pub(crate) faces: &'a [u32],
}

impl<'a> MeshSurfaceFaces<'a> {
  /// Returns the face lists of `mesh` in the order of the object's `surfaces`
  /// (`EditableMesh::get_surface_faces_in_surface_order`).
  ///
  /// # Errors
  ///
  /// Returns an error for a face list naming a surface the object does not have, a surface whose vertex format names
  /// other than one texture coordinate set, or a face past the mesh's.
  pub(crate) fn in_export_order(mesh: &'a EditableMesh, surfaces: &'a [EditableSurface]) -> XrfResult<Vec<Self>> {
    mesh
      .get_surface_faces_in_surface_order(surfaces)
      .map_err(|surface_faces| {
        XrfError::invalid(format!(
          "Mesh '{}' names surface '{}', which the object does not have",
          mesh.name, surface_faces.surface
        ))
      })?
      .into_iter()
      .map(|(index, surface_faces)| {
        let surface: &EditableSurface = &surfaces[index];

        if surface.get_fvf_texture_sets() != 1 {
          return Err(XrfError::invalid(format!(
            "Surface '{}' names other than one texture coordinate set, which the export requires",
            surface.name
          )));
        }

        if let Some(face) = surface_faces
          .faces
          .iter()
          .find(|face| **face as usize >= mesh.faces.len())
        {
          return Err(XrfError::invalid(format!(
            "Surface '{}' names face {face} of mesh '{}'",
            surface.name, mesh.name
          )));
        }

        Ok(Self {
          index,
          surface,
          faces: &surface_faces.faces,
        })
      })
      .collect()
  }
}
