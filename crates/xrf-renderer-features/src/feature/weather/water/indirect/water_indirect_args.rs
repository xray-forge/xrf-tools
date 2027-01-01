use xrf_renderer_core::GraphBuffer;

/// Indirect arguments of one full-screen triangle in the frame's graph, by which the refractive water copies the frame
/// and blurs its reflection.
///
/// They start with no instance. The fragments of the water's depth pass set one when any water is in front of the scene
/// (`fs_water_depth_drawn`), so without visible water the draws do nothing, in the same frame.
#[derive(Clone, Copy, Debug)]
pub(crate) struct WaterIndirectArgs {
  pub buffer: GraphBuffer,
}

impl WaterIndirectArgs {
  /// Vertices of a full-screen draw, one triangle over the target (`common/fullscreen`).
  pub(crate) const FULLSCREEN_VERTICES: u32 = 3;
  /// Arguments at the start of a frame: the full-screen triangle with no instance.
  pub(crate) const RESET: wgpu::util::DrawIndirectArgs = wgpu::util::DrawIndirectArgs {
    vertex_count: Self::FULLSCREEN_VERTICES,
    instance_count: 0,
    first_vertex: 0,
    first_instance: 0,
  };
  /// Size of the arguments in bytes.
  pub(crate) const BYTES: u64 = size_of::<wgpu::util::DrawIndirectArgs>() as u64;
}
