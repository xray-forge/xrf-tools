use xrf_geometry::MeshLevels;

/// One child of a static object's OGF: a surface's vertices and faces, as `CExportObjectOGF::SSplit::SavePart` writes
/// a part.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct RigidSplit {
  pub(crate) texture: String,
  pub(crate) shader: String,
  /// Its vertices as the tangent pass split them, each following no bone, and its faces, with the levels a progressive
  /// object is drawn from at a distance; the OGF keeps the vertices' positions, normals and texture coordinates.
  pub(crate) levels: MeshLevels,
}
