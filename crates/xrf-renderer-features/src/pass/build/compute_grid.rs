/// Lays a dispatch's workgroups over two dimensions when one would pass the device's limit: 65,535 on D3D12, also the
/// least Vulkan guarantees. Shaders read their index with `compute_index` (`common/compute_grid`).
#[derive(Clone, Copy, Debug)]
pub(crate) struct ComputeGrid {
  limit: u32,
}

impl ComputeGrid {
  pub(crate) fn new(device: &wgpu::Device) -> Self {
    Self::with_limit(device.limits().max_compute_workgroups_per_dimension)
  }

  pub(crate) fn with_limit(limit: u32) -> Self {
    Self { limit: limit.max(1) }
  }

  /// Returns the grid for `groups` workgroups: one row while they fit the limit, else rows of the limit.
  pub(crate) fn get_size(self, groups: u32) -> (u32, u32) {
    if groups <= self.limit {
      (groups, 1)
    } else {
      (self.limit, groups.div_ceil(self.limit))
    }
  }

  /// Dispatches `groups` workgroups over as many rows as the limit requires.
  pub(crate) fn dispatch(self, pass: &mut wgpu::ComputePass<'_>, groups: u32) {
    let (x, y): (u32, u32) = self.get_size(groups);

    pass.dispatch_workgroups(x, y, 1);
  }
}
