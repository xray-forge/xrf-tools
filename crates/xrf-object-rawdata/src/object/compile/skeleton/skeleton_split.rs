use xrf_geometry::MeshLevels;

/// Child of a skeleton OGF before it is written (`CExportSkeleton::SSplit`).
///
/// It holds the faces of every surface sharing an engine shader, a texture and a breakable part.
#[derive(Clone, Debug, PartialEq)]
pub struct SkeletonSplit {
  pub shader: String,
  pub texture: String,
  /// Breakable part of the bones, 0 for an object with no breakable bone.
  pub part: u16,
  /// Links of the widest vertex, one to four, the layout of every vertex in the child.
  pub link_count: u8,
  /// Bones followed by the vertices, ascending.
  pub used_bones: Vec<u16>,
  /// Vertices and faces, each face in its authored winding, with any detail levels.
  pub levels: MeshLevels,
}
