use xray_editable_level::EditableSceneObject;
use xray_editable_object::{EditableMesh, EditableObjectFile, EditableSurface, EditableSurfaceFaces};
use xrf_error::{XrfError, XrfResult};

/// Surfaces of a placed object, by name.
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

  /// Returns each face group of `mesh` with its surface, in the order `BuildMesh` walks them.
  ///
  /// # Errors
  ///
  /// Returns an error, as the Build stops, for a group naming a surface the object lacks.
  pub(crate) fn get_groups<'m>(
    &self,
    mesh: &'m EditableMesh,
  ) -> XrfResult<Vec<(&'a EditableSurface, &'m EditableSurfaceFaces)>> {
    let groups: Vec<(usize, &'m EditableSurfaceFaces)> = mesh
      .get_surface_faces_in_surface_order(self.surfaces)
      .map_err(|group| {
        XrfError::invalid(format!(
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
