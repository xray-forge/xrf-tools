use xrf_editable_level::EditableSceneObject;
use xrf_editable_object::{EditableMesh, EditableObjectFile, EditableSurface, EditableSurfaceFaces};
use xrf_error::{XrfError, XrfResult};

/// A placed object's surfaces, found by the names its meshes' face groups give them, as every walk of a build's
/// objects reads them.
pub(crate) struct LevelBuildSurfaces<'a> {
  reference: &'a str,
  surfaces: &'a [EditableSurface],
}

impl<'a> LevelBuildSurfaces<'a> {
  pub(crate) fn of(placed: &'a EditableSceneObject, object: &'a EditableObjectFile) -> Self {
    Self {
      reference: &placed.reference,
      surfaces: object.surfaces.as_deref().unwrap_or_default(),
    }
  }

  /// Each face group of `mesh` with the surface it names, in the order `BuildMesh` walks them
  /// (`EditableMesh::get_surface_faces_in_surface_order`).
  ///
  /// # Errors
  ///
  /// Returns an error, as the Build stops, for a group naming a surface the object does not hold.
  pub(crate) fn get_groups<'m>(
    &self,
    mesh: &'m EditableMesh,
  ) -> XrfResult<Vec<(&'a EditableSurface, &'m EditableSurfaceFaces)>> {
    let groups: Vec<(usize, &'m EditableSurfaceFaces)> = mesh
      .get_surface_faces_in_surface_order(self.surfaces)
      .map_err(|group| {
        XrfError::new_invalid_error(format!(
          "Object '{}' mesh '{}' names surface '{}' it does not hold",
          self.reference, mesh.name, group.surface
        ))
      })?;

    Ok(
      groups
        .into_iter()
        .map(|(index, group)| (&self.surfaces[index], group))
        .collect(),
    )
  }
}
