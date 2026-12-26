use crate::graph::resource::GraphBufferDescriptor;

/// Declared buffer: its descriptor, whether it is imported, and the usage gathered from its accesses.
#[derive(Clone, Debug)]
pub(crate) struct GraphBufferRecord {
  pub descriptor: GraphBufferDescriptor,
  pub is_imported: bool,
  pub usage: wgpu::BufferUsages,
}
