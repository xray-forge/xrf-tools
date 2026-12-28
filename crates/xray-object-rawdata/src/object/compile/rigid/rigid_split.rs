use xrf_geometry::MeshLevels;

/// Child of a static object's OGF, the vertices and faces of one surface (`CExportObjectOGF::SSplit::SavePart`).
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct RigidSplit {
  pub(crate) texture: String,
  pub(crate) shader: String,
  /// Vertices after the tangent pass, each following no bone, with the faces and any detail levels.
  ///
  /// The OGF keeps the positions, normals and texture coordinates.
  pub(crate) levels: MeshLevels,
}
