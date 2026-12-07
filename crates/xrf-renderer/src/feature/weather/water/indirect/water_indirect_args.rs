use xrf_renderer_core::GraphBuffer;

/// A frame's indirect arguments of one full-screen triangle, as the graph holds them, which the refractive water's copy
/// of the frame and its reflection's blur draw by: reset to no instance before the water's depth pass, whose
/// fragments set one where any of the water passes the scene's depth (`fs_water_depth_drawn`). Where no water pixel
/// shows they draw nothing, with no frame's delay.
#[derive(Clone, Copy, Debug)]
pub(crate) struct WaterIndirectArgs {
  pub buffer: GraphBuffer,
}

impl WaterIndirectArgs {
  /// The vertices a full-screen draw takes, one triangle over the target (`common/fullscreen`).
  pub(crate) const FULLSCREEN_VERTICES: u32 = 3;
  /// The arguments each frame starts from: the full-screen triangle, no instance of it.
  pub(crate) const RESET: wgpu::util::DrawIndirectArgs = wgpu::util::DrawIndirectArgs {
    vertex_count: Self::FULLSCREEN_VERTICES,
    instance_count: 0,
    first_vertex: 0,
    first_instance: 0,
  };
  /// Bytes the arguments take.
  pub(crate) const BYTES: u64 = size_of::<wgpu::util::DrawIndirectArgs>() as u64;
}
