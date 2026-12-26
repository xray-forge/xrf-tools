use xrf_error::XrfResult;
use xrf_renderer_core::{PipelineSet, RenderPipelineDescription, VertexLayout};

use crate::frame::readback::pick_target::PickTarget;
use crate::pass::build::pipeline_source::PipelineSource;
use crate::pass::view::view_binding::ViewBinding;
use crate::scene::level::page::helpers::gpu::helper_buffer::HelperBuffer;
use crate::scene::level::page::helpers::gpu::helper_icon_instance::HelperIconInstance;
use crate::scene::level::page::helpers::gpu::helper_vertex::HelperVertex;
use crate::scene::level::page::helpers::view::helper_draws::HelperDraws;

/// Draws a view's helpers into a pick's texel over the picked clusters, without a depth test: widened wires, then whole
/// icons.
pub(crate) struct HelperPickPass {
  view_layout: wgpu::BindGroupLayout,
  pipelines: PipelineSet<HelperPickPipelines>,
}

struct HelperPickPipelines {
  wires: wgpu::RenderPipeline,
  icons: wgpu::RenderPipeline,
}

impl HelperPickPass {
  /// Vertices of the quad that draws a wire or an icon.
  const QUAD: u32 = 6;

  /// Wire buffer items per wire: its two ends.
  const WIRE_ENDS: u32 = 2;

  /// # Errors
  ///
  /// Returns an error when the shader does not compose or compile.
  pub(crate) fn new(source: PipelineSource<'_>, view_layout: &wgpu::BindGroupLayout) -> XrfResult<Self> {
    Ok(Self {
      pipelines: PipelineSet::new(source.cache, Self::create_pipelines(source, view_layout)?),
      view_layout: view_layout.clone(),
    })
  }

  /// Rebuilds the pipelines after a shader library reload (`PipelineSet::refresh`), keeping the last ones if it fails.
  pub(crate) fn refresh(&mut self, source: PipelineSource<'_>) {
    if let Err(error) = self
      .pipelines
      .refresh(source.cache, || Self::create_pipelines(source, &self.view_layout))
    {
      log::error!("Helper pick shader rejected, picking with the last one: {error}");
    }
  }

  /// Draws `helpers` through `view`, the narrowed camera of the pick.
  pub(crate) fn draw(&self, pass: &mut wgpu::RenderPass<'_>, view: &ViewBinding, helpers: HelperDraws<'_>) {
    let draw = |pass: &mut wgpu::RenderPass<'_>, buffer: &HelperBuffer, instances: u32| {
      pass.set_vertex_buffer(0, buffer.buffer.slice(..));
      pass.draw(0..Self::QUAD, 0..instances);
    };

    pass.set_bind_group(0, &view.bind_group, &[]);
    pass.set_pipeline(&self.pipelines.wires);

    for wires in helpers.in_order().iter().filter_map(|part| part.wires) {
      draw(pass, wires, wires.count / Self::WIRE_ENDS);
    }

    pass.set_pipeline(&self.pipelines.icons);

    for icons in helpers.in_order().iter().filter_map(|part| part.icons) {
      draw(pass, icons, icons.count);
    }
  }

  fn create_pipelines(
    source: PipelineSource<'_>,
    view_layout: &wgpu::BindGroupLayout,
  ) -> XrfResult<HelperPickPipelines> {
    let create = |vertex: &'static str, layout: VertexLayout| -> XrfResult<wgpu::RenderPipeline> {
      source.get_render_pipeline(
        &RenderPipelineDescription::new("helper pick", "frame/helper_pick", vertex)
          .with_fragment("fs_helper_pick")
          .with_bind_group_layouts(&[Some(view_layout)])
          .with_vertex_layout(layout)
          .with_depth_stencil(wgpu::DepthStencilState {
            format: PickTarget::DEPTH_FORMAT,
            depth_write_enabled: Some(false),
            depth_compare: Some(wgpu::CompareFunction::Always),
            stencil: wgpu::StencilState::default(),
            bias: wgpu::DepthBiasState::default(),
          })
          .with_target(PickTarget::FORMAT.into()),
      )
    };

    Ok(HelperPickPipelines {
      wires: create(
        "vs_helper_pick",
        VertexLayout::new(
          HelperVertex::SIZE * u64::from(Self::WIRE_ENDS),
          wgpu::VertexStepMode::Instance,
          &HelperVertex::SEGMENT_ATTRIBUTES,
        ),
      )?,
      icons: create(
        "vs_helper_icon_pick",
        VertexLayout::new(
          HelperIconInstance::SIZE,
          wgpu::VertexStepMode::Instance,
          &HelperIconInstance::PICK_ATTRIBUTES,
        ),
      )?,
    })
  }
}
