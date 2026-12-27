use std::ops::Range;

use xrf_error::XrfResult;
use xrf_renderer_core::{PassParameters, PipelineSet, RasterContext, RenderPipelineDescription};

use crate::feature::effects::particles::particle_batch::ParticleBatch;
use crate::feature::effects::particles::particle_parameters::ParticleParameters;
use crate::frame::targets::view_targets::ViewTargets;
use crate::pass::build::pipeline_source::PipelineSource;
use crate::pass::view::view_binding::ViewBinding;
use crate::scene::level::particles::particle_blend::ParticleBlend;

/// Draws a level's particle sprites in display values over its finished scene (`DisplayBlendFeature`) after the
/// translucent surfaces, as `render_forward` does after combine. Each run of quads blends as its effect does, and reads
/// the scene's depth to test and fade against it without writing it.
///
/// The distorting effects' quads then draw into the distortion target, as `mapDistort` draws their `l_special` passes.
pub(crate) struct ParticlePass {
  layout: wgpu::BindGroupLayout,
  view_layout: wgpu::BindGroupLayout,
  texture_layout: wgpu::BindGroupLayout,
  clamped_sampler: wgpu::Sampler,
  pipelines: PipelineSet<ParticlePipelines>,
}

/// Pipelines of the pass, rebuilt together when the shader source changes.
struct ParticlePipelines {
  /// Colour pipeline of each blend, in [`ParticleBlend::ALL`]'s order.
  colour: Vec<wgpu::RenderPipeline>,
  /// Pipeline of `particle_distort`, blended over the distortion target by its alpha.
  distortion: wgpu::RenderPipeline,
}

impl ParticlePass {
  /// # Errors
  ///
  /// Returns an error when the shader does not compose or compile.
  pub(crate) fn new(
    source: PipelineSource<'_>,
    view_layout: &wgpu::BindGroupLayout,
    texture_layout: &wgpu::BindGroupLayout,
  ) -> XrfResult<Self> {
    let device: &wgpu::Device = source.device;

    let layout: wgpu::BindGroupLayout = ParticleParameters::create_layout(device);

    Ok(Self {
      pipelines: PipelineSet::new(
        source.cache,
        Self::create_pipelines(source, view_layout, &layout, texture_layout)?,
      ),
      // Like the textures' own sampler, but clamped to the edge, as `Texture clamp` addresses a sprite.
      clamped_sampler: device.create_sampler(&wgpu::SamplerDescriptor {
        label: Some("particles clamped"),
        address_mode_u: wgpu::AddressMode::ClampToEdge,
        address_mode_v: wgpu::AddressMode::ClampToEdge,
        address_mode_w: wgpu::AddressMode::ClampToEdge,
        mag_filter: wgpu::FilterMode::Linear,
        min_filter: wgpu::FilterMode::Linear,
        mipmap_filter: wgpu::MipmapFilterMode::Linear,
        anisotropy_clamp: 8,
        ..Default::default()
      }),
      view_layout: view_layout.clone(),
      texture_layout: texture_layout.clone(),
      layout,
    })
  }

  /// Rebuilds the pipelines after a shader library reload (`PipelineSet::refresh`), keeping the old ones when it fails.
  pub(crate) fn refresh(&mut self, source: PipelineSource<'_>) {
    if let Err(error) = self.pipelines.refresh(source.cache, || {
      Self::create_pipelines(source, &self.view_layout, &self.layout, &self.texture_layout)
    }) {
      log::error!("Particles rejected, drawing with the last ones: {error}");
    }
  }

  /// Returns the sampler of sprites whose surface clamps.
  pub(crate) fn get_clamped_sampler(&self) -> &wgpu::Sampler {
    &self.clamped_sampler
  }

  /// Draws every batch in display values, each with its own blend.
  pub(crate) fn record_colour(
    &self,
    context: &mut RasterContext<'_>,
    view: &ViewBinding,
    parameters: &ParticleParameters<'_>,
    texture_group: &wgpu::BindGroup,
    batches: &[ParticleBatch],
  ) {
    let pass: &mut wgpu::RenderPass<'static> = Self::bind(context, view, parameters, texture_group);

    for batch in batches {
      pass.set_pipeline(&self.pipelines.colour[batch.blend.get_index()]);
      pass.draw(Self::get_vertices(batch.first..batch.first + batch.count), 0..1);
    }
  }

  /// Draws the distorting sprites' runs into the distortion target.
  pub(crate) fn record_distortion(
    &self,
    context: &mut RasterContext<'_>,
    view: &ViewBinding,
    parameters: &ParticleParameters<'_>,
    texture_group: &wgpu::BindGroup,
    runs: &[Range<u32>],
  ) {
    let pass: &mut wgpu::RenderPass<'static> = Self::bind(context, view, parameters, texture_group);
    pass.set_pipeline(&self.pipelines.distortion);

    for run in runs {
      pass.draw(Self::get_vertices(run.clone()), 0..1);
    }
  }

  fn bind<'c>(
    context: &'c mut RasterContext<'_>,
    view: &ViewBinding,
    parameters: &ParticleParameters<'_>,
    texture_group: &wgpu::BindGroup,
  ) -> &'c mut wgpu::RenderPass<'static> {
    context.bind(parameters);

    let pass: &mut wgpu::RenderPass<'static> = context.get_pass();

    pass.set_bind_group(0, &view.bind_group, &[]);
    pass.set_bind_group(2, texture_group, &[]);
    pass
  }

  /// Returns the vertices of a run of quads, six a quad as `QuadIB` indexes them.
  fn get_vertices(quads: Range<u32>) -> Range<u32> {
    quads.start * 6..quads.end * 6
  }

  fn create_pipelines(
    source: PipelineSource<'_>,
    view_layout: &wgpu::BindGroupLayout,
    layout: &wgpu::BindGroupLayout,
    texture_layout: &wgpu::BindGroupLayout,
  ) -> XrfResult<ParticlePipelines> {
    let create = |label: &'static str,
                  (vertex, fragment): (&'static str, &'static str),
                  format: wgpu::TextureFormat,
                  blend: wgpu::BlendState|
     -> XrfResult<wgpu::RenderPipeline> {
      // todo: Cull `dfCulling` effects' quads by `dfCullCCW` as `CParticleEffect::Render` does; both sides draw.
      source.get_render_pipeline(
        &RenderPipelineDescription::new(label, "frame/particles", vertex)
          .with_fragment(fragment)
          .with_bind_group_layouts(&[Some(view_layout), Some(layout), Some(texture_layout)])
          .with_depth_stencil(wgpu::DepthStencilState {
            format: ViewTargets::DEPTH,
            depth_write_enabled: Some(false),
            depth_compare: Some(wgpu::CompareFunction::Greater),
            stencil: Default::default(),
            bias: Default::default(),
          })
          .with_target(wgpu::ColorTargetState {
            format,
            blend: Some(blend),
            write_mask: wgpu::ColorWrites::ALL,
          }),
      )
    };

    Ok(ParticlePipelines {
      colour: ParticleBlend::ALL
        .iter()
        .map(|blend| {
          let entry_points: (&'static str, &'static str) = match blend {
            ParticleBlend::Opaque | ParticleBlend::CutOut => ("vs_particle_covering", "fs_particle_opaque"),
            ParticleBlend::Blend => ("vs_particle_covering", "fs_particle_covering"),
            ParticleBlend::Add | ParticleBlend::AlphaAdd => ("vs_particle", "fs_particle"),
            ParticleBlend::Multiply => ("vs_particle", "fs_particle_multiplied"),
            ParticleBlend::MultiplyDoubled => ("vs_particle", "fs_particle_multiplied_doubled"),
          };

          create("particles", entry_points, ViewTargets::SCENE, blend.get_blend_state())
        })
        .collect::<XrfResult<_>>()?,
      // `blend(true, blend.srcalpha, blend.invsrcalpha)`, as the water blends into the same target.
      distortion: create(
        "particle distortion",
        ("vs_particle", "fs_distort"),
        ViewTargets::DISTORTION,
        wgpu::BlendState::ALPHA_BLENDING,
      )?,
    })
  }
}
