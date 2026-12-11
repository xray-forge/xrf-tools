use xrf_renderer_core::ShaderStruct;

/// One drawn part: a run of clusters, the surface it wears and the batch it is drawn in.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, bytemuck::Pod, bytemuck::Zeroable, ShaderStruct)]
#[shader(name = "Slot")]
pub(crate) struct StaticSlot {
  pub first_cluster: u32,
  pub cluster_count: u32,
  /// The place a single draw stands at; rows name their own.
  pub place: u32,
  /// [`StaticSlot::SINGLE`] or [`StaticSlot::LISTED`].
  pub kind: u32,
  /// Its batch's draw list, the batch's index in `StaticBatch::ALL`.
  pub batch: u32,
  pub surface: u32,
  /// The surface passes its surface takes part in, a bit each by the `StaticSurfacePass` index: the draw lists the
  /// cull appends it to beside its batch's.
  pub passes: u32,
  /// Its batch's vertex layout, by the `StaticLayout` index, which the cull finds its surface passes' draw lists by.
  pub vertex_layout: u32,
}

impl StaticSlot {
  /// Drawn once, at its own place: a sector's baked geometry.
  pub(crate) const SINGLE: u32 = 1;
  /// Drawn at every place its rows name: an instanced tree.
  pub(crate) const LISTED: u32 = 2;
}
