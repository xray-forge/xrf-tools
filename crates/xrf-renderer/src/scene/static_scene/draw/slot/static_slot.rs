use xrf_renderer_core::ShaderStruct;

/// A drawn part: a run of clusters with its surface and batch.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, bytemuck::Pod, bytemuck::Zeroable, ShaderStruct)]
#[shader(name = "Slot")]
pub(crate) struct StaticSlot {
  pub first_cluster: u32,
  pub cluster_count: u32,
  /// Place of a single draw; rows name their own.
  pub place: u32,
  /// [`StaticSlot::SINGLE`] or [`StaticSlot::LISTED`].
  pub kind: u32,
  /// Index of its batch in `StaticBatch::ALL`, and so of its draw list.
  pub batch: u32,
  pub surface: u32,
  /// Surface passes it takes part in, one bit each by `StaticSurfacePass` index; the cull fills their draw lists.
  pub passes: u32,
  /// Vertex layout, by `StaticLayout` index, which selects the draw lists of its surface passes.
  pub vertex_layout: u32,
}

impl StaticSlot {
  /// Drawn once, at its own place, like a sector's baked geometry.
  pub(crate) const SINGLE: u32 = 1;
  /// Drawn at every place its rows name, like an instanced tree.
  pub(crate) const LISTED: u32 = 2;
}
