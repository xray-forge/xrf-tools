/// Kind of a visual tree node (`g_tree`'s `OGF_Base` kinds).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GeometryNodeKind {
  /// Static visual, by index into [`crate::geometry::visual::geometry_visuals::GeometryVisuals::visuals`].
  Visual(u32),
  /// Multi-use placement, by index into [`crate::geometry::model::geometry_models::GeometryModels::trees`].
  Tree(u32),
  /// LOD node over its trees, by index into [`crate::geometry::model::geometry_models::GeometryModels::lods`].
  Lod(u32),
  /// Hierarchy node over other nodes (`OGF_Node`, `MT_HIERRARHY`), by index into the tree.
  Hierarchy(Vec<u32>),
}
