use crate::pipeline::pipeline_constants::PipelineConstants;
use crate::pipeline::shader_permutation::ShaderPermutation;

/// Full description of a compute pipeline, used as its key in the pipeline cache.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct ComputePipelineDescription {
  pub label: &'static str,
  pub module: &'static str,
  pub entry_point: &'static str,
  pub constants: PipelineConstants,
  /// Bind group layouts by index, `None` for an unused slot, compared by identity.
  pub bind_group_layouts: Vec<Option<wgpu::BindGroupLayout>>,
  /// Bytes of immediates in the pipeline layout, zero for most.
  pub immediate_size: u32,
}

impl ComputePipelineDescription {
  pub fn new(label: &'static str, module: &'static str, entry_point: &'static str) -> Self {
    Self {
      label,
      module,
      entry_point,
      constants: PipelineConstants::default(),
      bind_group_layouts: Vec::new(),
      immediate_size: 0,
    }
  }

  pub fn with_permutation(mut self, permutation: &impl ShaderPermutation) -> Self {
    self.constants = PipelineConstants::of(permutation);
    self
  }

  /// Sets the bind group layouts by index, `None` for an unused slot.
  pub fn with_bind_group_layouts(mut self, layouts: &[Option<&wgpu::BindGroupLayout>]) -> Self {
    self.bind_group_layouts = layouts.iter().map(|layout| layout.cloned()).collect();
    self
  }

  /// Sets the bytes of immediates, which a dispatch reads as `set_immediates` last wrote them.
  pub fn with_immediate_size(mut self, bytes: u32) -> Self {
    self.immediate_size = bytes;
    self
  }
}
