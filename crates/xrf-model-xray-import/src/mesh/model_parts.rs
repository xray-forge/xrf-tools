use xrf_error::{XrfError, XrfResult};
use xrf_gltf::GltfBuilder;
use xrf_gltf::json::mesh::Primitive;
use xrf_gltf::json::{Index, Material};
use xrf_visual::{VisualPackage, VisualSkipCause};

use crate::mesh::model_geometry::ModelGeometry;
use crate::mesh::model_materials::ModelMaterials;

/// Drawn parts of a model as the primitives of one mesh.
#[derive(Debug, Default)]
pub(crate) struct ModelParts {
  pub(crate) primitives: Vec<Primitive>,
  pub(crate) vertices: usize,
  pub(crate) triangles: usize,
  /// Vertices whose texture coordinates or normal were put right.
  pub(crate) repaired_vertices: usize,
}

impl ModelParts {
  /// Writes the parts of `package` into `builder`, each with its material of `materials`.
  ///
  /// # Errors
  ///
  /// Returns an error when a part cannot be taken whole, or there is none to draw.
  pub(crate) fn push_into(
    builder: &mut GltfBuilder,
    package: &VisualPackage,
    materials: &mut ModelMaterials<'_>,
  ) -> XrfResult<Self> {
    let mut parts: Self = Self::default();

    Self::check(package)?;

    for part in package.list_drawn() {
      let geometry: ModelGeometry = ModelGeometry::read(part.geometry.get_default_level(), part.mesh)
        .map_err(|error| XrfError::invalid(format!("Part {} cannot be imported: {error}", part.submesh.index)))?;

      parts.vertices += geometry.vertices.len();
      parts.triangles += geometry.indices.len() / 3;
      parts.repaired_vertices += geometry.repaired;

      let material: Index<Material> = materials.describe(builder, part.submesh)?;

      parts.primitives.push(geometry.push_into(builder, material));
    }

    if parts.primitives.is_empty() {
      return Err(XrfError::invalid("The model has no parts to draw"));
    }

    Ok(parts)
  }

  /// Checks that every part of a model can be drawn.
  fn check(package: &VisualPackage) -> XrfResult {
    match package
      .description
      .submeshes
      .iter()
      .find_map(|submesh| submesh.skipped().map(|skip| (submesh.index, skip)))
    {
      Some((index, (cause, reason))) => Err(XrfError::invalid(format!(
        "Part {index} cannot be imported: its geometry is {}: {reason}",
        match cause {
          VisualSkipCause::Unsupported => "of an unsupported kind",
          VisualSkipCause::Malformed => "malformed",
        }
      ))),
      None => Ok(()),
    }
  }
}
