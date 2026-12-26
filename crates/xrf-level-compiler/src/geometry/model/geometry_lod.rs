use crate::geometry::model::geometry_lod_vertex::GeometryLodVertex;

/// LOD of a multi-use reference, an `MT_LOD` node (`OGF_LOD`): the impostor's eight quads, placed by the reference,
/// over its tree visuals.
#[derive(Clone, Debug, PartialEq)]
pub struct GeometryLod {
  /// Index into `build.prj`'s multi-use references.
  pub reference: u32,
  /// `build.prj` material of the quads.
  pub material: u32,
  pub sector: u16,
  /// Tree visuals it replaces, by index into [`crate::geometry::model::geometry_models::GeometryModels::trees`].
  pub trees: Vec<u32>,
  pub faces: [[GeometryLodVertex; 4]; 8],
}
