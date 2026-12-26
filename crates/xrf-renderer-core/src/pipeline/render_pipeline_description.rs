use crate::pipeline::pipeline_constants::PipelineConstants;
use crate::pipeline::shader_permutation::ShaderPermutation;
use crate::pipeline::vertex_layout::VertexLayout;

/// Full description of a render pipeline, used as its key in the pipeline cache.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct RenderPipelineDescription {
  pub label: &'static str,
  pub module: &'static str,
  pub vertex_entry: &'static str,
  /// `None` for a depth-only pipeline.
  pub fragment_entry: Option<&'static str>,
  pub constants: PipelineConstants,
  /// Bind group layouts by index, `None` for an unused slot, compared by identity.
  pub bind_group_layouts: Vec<Option<wgpu::BindGroupLayout>>,
  /// Bytes of immediates in the pipeline layout, zero for most.
  pub immediate_size: u32,
  pub vertex_layouts: Vec<VertexLayout>,
  pub primitive: wgpu::PrimitiveState,
  pub depth_stencil: Option<wgpu::DepthStencilState>,
  pub multisample: wgpu::MultisampleState,
  pub targets: Vec<Option<wgpu::ColorTargetState>>,
}

impl RenderPipelineDescription {
  /// Creates a description with one vertex entry point and no targets.
  pub fn new(label: &'static str, module: &'static str, vertex_entry: &'static str) -> Self {
    Self {
      label,
      module,
      vertex_entry,
      fragment_entry: None,
      constants: PipelineConstants::default(),
      bind_group_layouts: Vec::new(),
      immediate_size: 0,
      vertex_layouts: Vec::new(),
      primitive: wgpu::PrimitiveState::default(),
      depth_stencil: None,
      multisample: wgpu::MultisampleState::default(),
      targets: Vec::new(),
    }
  }

  pub fn with_fragment(mut self, entry: &'static str) -> Self {
    self.fragment_entry = Some(entry);
    self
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

  /// Sets the bytes of immediates, which a draw writes with `set_immediates`.
  pub fn with_immediate_size(mut self, bytes: u32) -> Self {
    self.immediate_size = bytes;
    self
  }

  pub fn with_vertex_layout(mut self, layout: VertexLayout) -> Self {
    self.vertex_layouts.push(layout);
    self
  }

  pub fn with_primitive(mut self, primitive: wgpu::PrimitiveState) -> Self {
    self.primitive = primitive;
    self
  }

  pub fn with_depth_stencil(mut self, depth_stencil: wgpu::DepthStencilState) -> Self {
    self.depth_stencil = Some(depth_stencil);
    self
  }

  /// Sets the colour targets in attachment order, `None` for a slot nothing draws into.
  pub fn with_targets(mut self, targets: Vec<Option<wgpu::ColorTargetState>>) -> Self {
    self.targets = targets;
    self
  }

  pub fn with_target(mut self, target: wgpu::ColorTargetState) -> Self {
    self.targets.push(Some(target));
    self
  }
}
