use crate::graph::graph_owner::GraphOwner;
use crate::graph::resource::GraphTextureDescriptor;

/// Declared texture: its descriptor, whether it is imported, its owner and tags, and the usage gathered from its
/// accesses.
#[derive(Clone, Debug)]
pub(crate) struct GraphTextureRecord {
  pub descriptor: GraphTextureDescriptor,
  pub is_imported: bool,
  pub usage: wgpu::TextureUsages,
  /// Graph owner at the time of the declaration.
  pub owner: GraphOwner,
  /// Tags added by `FrameGraph::tag_texture`.
  pub tags: Vec<&'static str>,
}
