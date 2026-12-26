/// Source of a visual's light.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GeometryVisualLight {
  /// Vertex colours, for a compiler shader with `bLIGHT_Vertex`.
  Vertex,
  /// Lightmap, or an implicitly lit texture's map.
  Lightmap,
  /// Tree colours of the placements, for a multi-use model's visual.
  Tree,
}
