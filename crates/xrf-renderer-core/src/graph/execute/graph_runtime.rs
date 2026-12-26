use crate::alloc::UploadRing;
use crate::graph::pool::{AttachmentViewCache, TransientPool};
use crate::graph::timing::GraphTimer;
use crate::param::{BindGroupCache, UniformBinding};
use crate::shader::ShaderType;

/// State that frame graphs keep between frames: pooled transients, bind groups, attachment views, the upload ring and
/// the pass timer.
pub struct GraphRuntime {
  pub pool: TransientPool,
  pub bind_groups: BindGroupCache,
  pub attachment_views: AttachmentViewCache,
  /// Upload ring, filled while a frame is declared and flushed when it executes.
  pub uploads: UploadRing,
  pub timer: GraphTimer,
}

impl GraphRuntime {
  /// Initial bytes of the upload ring, which grows as frames need.
  const UPLOAD_CAPACITY: u64 = 16 * 1024;

  pub fn new(device: &wgpu::Device, queue: &wgpu::Queue) -> Self {
    Self {
      pool: TransientPool::new(),
      bind_groups: BindGroupCache::new(),
      attachment_views: AttachmentViewCache::default(),
      uploads: UploadRing::new(
        device,
        "graph uploads",
        wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::STORAGE,
        Self::UPLOAD_CAPACITY,
      ),
      timer: GraphTimer::new(device, queue),
    }
  }

  /// Drops the pooled transients, bind groups and attachment views, for a renderer that draws no frames.
  ///
  /// Idle limits count frames, so without frames these resources would never be released. The next frame makes what it
  /// needs again.
  pub fn forget_frames(&mut self) {
    self.pool.clear();
    self.bind_groups.clear_groups();
    self.attachment_views.clear();
  }

  /// Drops the pooled transients, bind groups and attachment views that the last executed frame did not use.
  ///
  /// Call it for a frame drawn at new sizes. Resources of the old sizes are not used again, and one set per frame, as
  /// while a window is dragged, can exhaust GPU memory before the idle limits release them.
  pub fn forget_unused(&mut self) {
    self.pool.forget_unused();
    self.bind_groups.forget_unused();
    self.attachment_views.forget_unused();
  }

  /// Pushes `value` to the upload ring and returns its uniform binding for this frame.
  pub fn push_uniform<T: ShaderType + bytemuck::Pod>(&mut self, value: &T) -> UniformBinding<T> {
    UniformBinding::new(self.uploads.push(value))
  }
}
