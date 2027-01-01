use xrf_error::XrfResult;
use xrf_material::MaterialBlend;
use xrf_renderer_core::{PassParameters, PipelineSet, RasterContext, RenderPipelineDescription};

use crate::feature::effects::thunder::thunder_parameters::ThunderParameters;
use crate::frame::targets::view_targets::ViewTargets;
use crate::pass::build::pipeline_source::PipelineSource;
use crate::pass::view::view_binding::ViewBinding;
use crate::scene::level::particles::particle_blend::ParticleBlend;

/// Vertex entries of a strike in `shaders/frame/thunder.wgsl`: its model, its top glow, then its middle one.
const ENTRIES: [&str; 3] = ["vs_model", "vs_glow_top", "vs_glow_center"];

/// Blends a bolt may have: blended, added, alpha added, multiplied, multiplied twice over.
const BLENDS: [ParticleBlend; 5] = [
  ParticleBlend::Blend,
  ParticleBlend::Add,
  ParticleBlend::AlphaAdd,
  ParticleBlend::Multiply,
  ParticleBlend::MultiplyDoubled,
];

/// Draws the striking bolt over a viewport's finished scene, after the rain: its model and its two glows, each by its
/// own blend and tested against the G-buffer's depth without writing it.
pub(crate) struct ThunderPass {
  layout: wgpu::BindGroupLayout,
  view_layout: wgpu::BindGroupLayout,
  sampler: wgpu::Sampler,
  /// Pipelines by `ENTRIES`, then by `BLENDS`.
  pipelines: PipelineSet<Vec<wgpu::RenderPipeline>>,
}

impl ThunderPass {
  /// # Errors
  ///
  /// Returns an error when the shader does not compose or compile.
  pub(crate) fn new(source: PipelineSource<'_>, view_layout: &wgpu::BindGroupLayout) -> XrfResult<Self> {
    let device: &wgpu::Device = source.device;

    let layout: wgpu::BindGroupLayout = ThunderParameters::create_layout(device);

    Ok(Self {
      pipelines: PipelineSet::new(source.cache, Self::create_pipelines(source, view_layout, &layout)?),
      sampler: device.create_sampler(&wgpu::SamplerDescriptor {
        label: Some("thunder"),
        mag_filter: wgpu::FilterMode::Linear,
        min_filter: wgpu::FilterMode::Linear,
        mipmap_filter: wgpu::MipmapFilterMode::Linear,
        ..Default::default()
      }),
      view_layout: view_layout.clone(),
      layout,
    })
  }

  /// Rebuilds the pipelines after a shader library reload (`PipelineSet::refresh`), keeping the old ones when it fails.
  pub(crate) fn refresh(&mut self, source: PipelineSource<'_>) {
    if let Err(error) = self.pipelines.refresh(source.cache, || {
      Self::create_pipelines(source, &self.view_layout, &self.layout)
    }) {
      log::error!("Thunder rejected, striking with the last one: {error}");
    }
  }

  /// Returns the sampler of the strike's textures.
  pub(crate) fn get_sampler(&self) -> &wgpu::Sampler {
    &self.sampler
  }

  /// Draws the strike's model, if it has one, then both glows, each with its own blend.
  pub(crate) fn record(
    &self,
    context: &mut RasterContext<'_>,
    view: &ViewBinding,
    entries: &[ThunderParameters<'_>; 3],
    blends: [MaterialBlend; 3],
    model_indices: u32,
  ) {
    context.get_pass().set_bind_group(0, &view.bind_group, &[]);

    for (entry, (parameters, blend)) in entries.iter().zip(blends).enumerate() {
      let vertices: u32 = if entry == 0 { model_indices } else { 6 };

      if vertices == 0 {
        continue;
      }

      context.bind(parameters);
      context
        .get_pass()
        .set_pipeline(&self.pipelines[entry * BLENDS.len() + Self::get_blend_index(Self::get_blend(blend))]);
      context.get_pass().draw(0..vertices, 0..1);
    }
  }

  fn create_pipelines(
    source: PipelineSource<'_>,
    view_layout: &wgpu::BindGroupLayout,
    layout: &wgpu::BindGroupLayout,
  ) -> XrfResult<Vec<wgpu::RenderPipeline>> {
    ENTRIES
      .iter()
      .flat_map(|entry| BLENDS.iter().map(move |blend| (*entry, *blend)))
      .map(|(entry, blend)| {
        let component: wgpu::BlendComponent = blend.get_component();

        // Both sides are drawn, as with `CULL_NONE`; a glow always faces the view.
        source.get_render_pipeline(
          &RenderPipelineDescription::new("thunder", "frame/thunder", entry)
            .with_fragment(if blend.is_multiplied() {
              "fs_thunder_multiplied"
            } else {
              "fs_thunder"
            })
            .with_bind_group_layouts(&[Some(view_layout), Some(layout)])
            .with_depth_stencil(wgpu::DepthStencilState {
              format: ViewTargets::DEPTH,
              depth_write_enabled: Some(false),
              depth_compare: Some(wgpu::CompareFunction::Greater),
              stencil: Default::default(),
              bias: Default::default(),
            })
            .with_target(wgpu::ColorTargetState {
              format: ViewTargets::SCENE,
              blend: Some(wgpu::BlendState {
                color: component,
                alpha: component,
              }),
              write_mask: wgpu::ColorWrites::ALL,
            }),
        )
      })
      .collect()
  }

  /// Returns a bolt's blend among `BLENDS`. One that would replace the scene is added, as light hides nothing.
  fn get_blend(blend: MaterialBlend) -> ParticleBlend {
    let blend: ParticleBlend = ParticleBlend::from(blend);

    if BLENDS.contains(&blend) {
      blend
    } else {
      ParticleBlend::Add
    }
  }

  /// Returns the index in `BLENDS` of a blend from `get_blend`, which returns no other.
  fn get_blend_index(blend: ParticleBlend) -> usize {
    BLENDS
      .iter()
      .position(|it| *it == blend)
      .expect("a thunderbolt draws with its own blends alone")
  }
}

#[cfg(test)]
mod tests {
  use xrf_material::MaterialBlend;

  use super::{BLENDS, ThunderPass};
  use crate::scene::level::particles::particle_blend::ParticleBlend;

  #[test]
  fn composites_each_part_by_its_blend_and_adds_one_that_would_replace_the_scene() {
    let add = |is_weighted: bool| MaterialBlend::Additive {
      cutoff: 0.0,
      is_weighted,
    };

    for (material, blend) in [
      (MaterialBlend::Alpha { cutoff: 0.0 }, ParticleBlend::Blend),
      (add(false), ParticleBlend::Add),
      (add(true), ParticleBlend::AlphaAdd),
      (MaterialBlend::Multiply { is_doubled: false }, ParticleBlend::Multiply),
      (
        MaterialBlend::Multiply { is_doubled: true },
        ParticleBlend::MultiplyDoubled,
      ),
      (MaterialBlend::Opaque, ParticleBlend::Add),
      (MaterialBlend::Masked { cutoff: 0.5 }, ParticleBlend::Add),
    ] {
      assert_eq!(ThunderPass::get_blend(material), blend, "{material:?}");
      assert_eq!(BLENDS[ThunderPass::get_blend_index(blend)], blend, "{material:?}");
    }
  }
}
