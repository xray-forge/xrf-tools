/// Key of interchangeable transient buffers: size and gathered usage.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct TransientBufferKey {
  pub size: u64,
  pub usage: wgpu::BufferUsages,
}
