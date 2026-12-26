use crate::param::acceleration_structure_binding::AccelerationStructureBinding;

/// Resource of one binding for this frame.
#[derive(Clone, Debug)]
pub enum PassBinding<'r> {
  /// Whole buffer.
  Buffer(&'r wgpu::Buffer),
  BufferRange {
    buffer: &'r wgpu::Buffer,
    offset: u64,
    size: u64,
  },
  TextureView(&'r wgpu::TextureView),
  /// Views of a binding array, one per element.
  TextureViewArray(Vec<&'r wgpu::TextureView>),
  Sampler(&'r wgpu::Sampler),
  AccelerationStructure(AccelerationStructureBinding<'r>),
}
