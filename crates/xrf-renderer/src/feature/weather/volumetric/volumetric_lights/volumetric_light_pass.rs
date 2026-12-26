use xrf_error::XrfResult;
use xrf_renderer_core::{PassParameters, PipelineSet, RasterContext, RenderPipelineDescription};

use crate::feature::weather::volumetric::volumetric_lights::volumetric_light_parameters::VolumetricLightParameters;
use crate::frame::targets::view_targets::ViewTargets;
use crate::pass::build::pipeline_source::PipelineSource;
use crate::pass::view::view_binding::ViewBinding;

/// Draws the shafts of the shadowed local lights (`accum_volumetric`) as additive slices, at half the frame's size.
///
/// The slices are tested against the frame's depth, downsampled to that size, without writing it. The composite of the
/// sun's shafts upsamples the result and adds it to the frame.
pub(crate) struct VolumetricLightPass {
  layout: wgpu::BindGroupLayout,
  view_layout: wgpu::BindGroupLayout,
  texture_layout: wgpu::BindGroupLayout,
  pipelines: PipelineSet<VolumetricLightPipelines>,
}

impl VolumetricLightPass {
  /// Format that the shafts accumulate in, as `rt_Generic_2` in the engine.
  pub(crate) const FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba16Float;

  /// # Errors
  ///
  /// Returns an error when the shader does not compose or compile.
  pub(crate) fn new(
    source: PipelineSource<'_>,
    view_layout: &wgpu::BindGroupLayout,
    texture_layout: &wgpu::BindGroupLayout,
  ) -> XrfResult<Self> {
    let device: &wgpu::Device = source.device;

    let layout: wgpu::BindGroupLayout = VolumetricLightParameters::create_layout(device);

    Ok(Self {
      pipelines: PipelineSet::new(
        source.cache,
        Self::create_pipelines(source, [view_layout, &layout, texture_layout])?,
      ),
      layout,
      view_layout: view_layout.clone(),
      texture_layout: texture_layout.clone(),
    })
  }

  /// Rebuilds the pipelines after a shader library reload (`PipelineSet::refresh`), keeping the last ones when the
  /// rebuild fails.
  pub(crate) fn refresh(&mut self, source: PipelineSource<'_>) {
    if let Err(error) = self.pipelines.refresh(source.cache, || {
      Self::create_pipelines(source, [&self.view_layout, &self.layout, &self.texture_layout])
    }) {
      log::error!("Volumetric lights rejected, drawing with the last ones: {error}");
    }
  }

  /// Draws the slices of each volume; `slices` holds the count of each, in the order of the parameters.
  pub(crate) fn record(
    &self,
    context: &mut RasterContext<'_>,
    view: &ViewBinding,
    parameters: &VolumetricLightParameters<'_>,
    textures: &wgpu::BindGroup,
    slices: &[u32],
  ) {
    context.bind(parameters);

    let pass: &mut wgpu::RenderPass<'static> = context.get_pass();

    pass.set_pipeline(&self.pipelines.slices);
    pass.set_bind_group(0, &view.bind_group, &[]);
    pass.set_bind_group(2, textures, &[]);

    for (volume, count) in slices.iter().enumerate() {
      let volume: u32 = volume as u32;

      pass.draw(0..count * 6, volume..volume + 1);
    }
  }

  /// Downsamples the frame's depth to the half-size depth that the slices are tested against.
  pub(crate) fn record_depth(
    &self,
    context: &mut RasterContext<'_>,
    view: &ViewBinding,
    parameters: &VolumetricLightParameters<'_>,
    textures: &wgpu::BindGroup,
  ) {
    context.bind(parameters);

    let pass: &mut wgpu::RenderPass<'static> = context.get_pass();

    pass.set_pipeline(&self.pipelines.depth);
    pass.set_bind_group(0, &view.bind_group, &[]);
    pass.set_bind_group(2, textures, &[]);
    pass.draw(0..3, 0..1);
  }

  fn create_pipelines(
    source: PipelineSource<'_>,
    layouts: [&wgpu::BindGroupLayout; 3],
  ) -> XrfResult<VolumetricLightPipelines> {
    let bind_group_layouts: [Option<&wgpu::BindGroupLayout>; 3] = layouts.map(Some);
    let added: wgpu::BlendComponent = wgpu::BlendComponent {
      src_factor: wgpu::BlendFactor::One,
      dst_factor: wgpu::BlendFactor::One,
      operation: wgpu::BlendOperation::Add,
    };

    let slices: wgpu::RenderPipeline = source.get_render_pipeline(
      &RenderPipelineDescription::new("volumetric lights", "frame/volumetric_lights", "vs_volumetric_light")
        .with_fragment("fs_volumetric_light")
        .with_bind_group_layouts(&bind_group_layouts)
        // `accum_volumetric.s`: both sides are drawn, with the depth tested and not written.
        .with_primitive(wgpu::PrimitiveState {
          cull_mode: None,
          ..Default::default()
        })
        .with_depth_stencil(wgpu::DepthStencilState {
          format: ViewTargets::DEPTH,
          depth_write_enabled: Some(false),
          depth_compare: Some(wgpu::CompareFunction::GreaterEqual),
          stencil: Default::default(),
          bias: Default::default(),
        })
        .with_target(wgpu::ColorTargetState {
          format: Self::FORMAT,
          blend: Some(wgpu::BlendState {
            color: added,
            alpha: added,
          }),
          write_mask: wgpu::ColorWrites::COLOR,
        }),
    )?;
    let depth: wgpu::RenderPipeline = source.get_render_pipeline(
      &RenderPipelineDescription::new("volumetric lights depth", "frame/volumetric_lights", "vs_fullscreen")
        .with_fragment("fs_volume_depth")
        .with_bind_group_layouts(&bind_group_layouts)
        .with_depth_stencil(wgpu::DepthStencilState {
          format: ViewTargets::DEPTH,
          depth_write_enabled: Some(true),
          depth_compare: Some(wgpu::CompareFunction::Always),
          stencil: Default::default(),
          bias: Default::default(),
        }),
    )?;

    Ok(VolumetricLightPipelines { slices, depth })
  }
}

/// Pipelines of the lights' shafts: the slices, and the half-size depth they are tested against.
struct VolumetricLightPipelines {
  slices: wgpu::RenderPipeline,
  depth: wgpu::RenderPipeline,
}
