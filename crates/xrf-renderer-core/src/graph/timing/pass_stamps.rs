/// The stamps a pass is to write where it begins and ends.
pub(crate) struct PassStamps {
  pub queries: wgpu::QuerySet,
  pub begin: u32,
  pub end: u32,
}

impl PassStamps {
  pub(crate) fn to_render(&self) -> wgpu::RenderPassTimestampWrites<'_> {
    wgpu::RenderPassTimestampWrites {
      query_set: &self.queries,
      beginning_of_pass_write_index: Some(self.begin),
      end_of_pass_write_index: Some(self.end),
    }
  }

  pub(crate) fn to_compute(&self) -> wgpu::ComputePassTimestampWrites<'_> {
    wgpu::ComputePassTimestampWrites {
      query_set: &self.queries,
      beginning_of_pass_write_index: Some(self.begin),
      end_of_pass_write_index: Some(self.end),
    }
  }
}
