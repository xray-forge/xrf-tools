use xrf_error::XrfResult;
use xrf_material::XraySurfaceDraw;
use xrf_renderer_core::{PassParameters, PipelineSet, RasterContext, RenderPipelineDescription};

use crate::feature::effects::thunder::thunder_parameters::ThunderParameters;
use crate::frame::targets::view_targets::ViewTargets;
use crate::pass::build::pipeline_source::PipelineSource;
use crate::pass::view::view_binding::ViewBinding;
use crate::scene::level::particles::particle_blend::ParticleBlend;

/// Vertex entries of a strike in `shaders/frame/thunder.wgsl`: its model, its top glow, then its middle one.
const ENTRIES: [&str; 3] = ["vs_model", "vs_glow_top", "vs_glow_center"];

/// Blends a bolt's shader may use: blended, added, alpha added, multiplied, multiplied twice over.
const BLENDS: [ParticleBlend; 5] = [
  ParticleBlend::Blend,
  ParticleBlend::Add,
  ParticleBlend::AlphaAdd,
  ParticleBlend::Multiply,
  ParticleBlend::MultiplyDoubled,
];

/// Draws the striking bolt over a viewport's finished scene, as `dxThunderboltRender` does after the rain: its model
/// and its two glows, each blended as its shader says and tested against the G-buffer's depth without writing it.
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
    draws: [XraySurfaceDraw; 3],
    model_indices: u32,
  ) {
    context.get_pass().set_bind_group(0, &view.bind_group, &[]);

    for (entry, (parameters, draw)) in entries.iter().zip(draws).enumerate() {
      let vertices: u32 = if entry == 0 { model_indices } else { 6 };

      if vertices == 0 {
        continue;
      }

      context.bind(parameters);
      context
        .get_pass()
        .set_pipeline(&self.pipelines[entry * BLENDS.len() + Self::get_blend_index(Self::get_blend(draw))]);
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

  /// Returns a shader's blend among `BLENDS`. One that blends nothing, or overwrites the background, is added, as the
  /// engine adds its lightning.
  fn get_blend(draw: XraySurfaceDraw) -> ParticleBlend {
    ParticleBlend::of(draw)
      .filter(|blend| BLENDS.contains(blend))
      .unwrap_or(ParticleBlend::Add)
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
  use xrf_material::XraySurfaceDraw;

  use super::{BLENDS, ThunderPass};
  use crate::scene::level::particles::particle_blend::ParticleBlend;

  #[test]
  fn composites_each_draw_by_its_blend_and_adds_what_has_none_among_them() {
    for (draw, blend) in [
      (XraySurfaceDraw::Blended { reference: 0 }, ParticleBlend::Blend),
      (
        XraySurfaceDraw::Added {
          reference: 0,
          is_weighted: false,
        },
        ParticleBlend::Add,
      ),
      (
        XraySurfaceDraw::Added {
          reference: 0,
          is_weighted: true,
        },
        ParticleBlend::AlphaAdd,
      ),
      (
        XraySurfaceDraw::Multiplied { is_doubled: false },
        ParticleBlend::Multiply,
      ),
      (
        XraySurfaceDraw::Multiplied { is_doubled: true },
        ParticleBlend::MultiplyDoubled,
      ),
      (XraySurfaceDraw::Opaque, ParticleBlend::Add),
      (XraySurfaceDraw::AlphaTested { reference: 0 }, ParticleBlend::Add),
      (XraySurfaceDraw::Invisible, ParticleBlend::Add),
      (XraySurfaceDraw::Water { is_soft: true }, ParticleBlend::Add),
    ] {
      assert_eq!(ThunderPass::get_blend(draw), blend, "{draw:?}");
      assert_eq!(BLENDS[ThunderPass::get_blend_index(blend)], blend, "{draw:?}");
    }
  }
}
