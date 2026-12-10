use xrf_error::XrfResult;
use xrf_renderer_core::{PassParameters, PipelineSet, RasterContext};

use crate::feature::weather::wet::draw::wet_apply_parameters::WetApplyParameters;
use crate::feature::weather::wet::draw::wet_draw::WetDraw;
use crate::feature::weather::wet::draw::wet_patch_parameters::WetPatchParameters;
use crate::feature::weather::wet::puddles::dry_surface::DrySurface;
use crate::feature::weather::wet::wet_stage::WetStage;
use crate::frame::targets::view_targets::ViewTargets;
use crate::pass::build::fullscreen_pipeline::create_fullscreen_pipeline_into;
use crate::pass::build::pipeline_source::PipelineSource;
use crate::pass::view::view_binding::ViewBinding;

/// Rain on the G-buffer before any light, as `draw_rain` wets it (`r3_rendertarget_draw_rain.cpp`): where the rain
/// reaches near the camera its normals patched into the light target, borrowed before the sun clears it, then in one
/// pass written back with the albedo darkened and the gloss raised by how wet it is. With puddles, the same two stages
/// wet the surfaces out to the distance and gather puddles on terrain.
pub(crate) struct WetPass {
  view_layout: wgpu::BindGroupLayout,
  /// The patch's, then the write back's and the wetting's.
  layouts: [wgpu::BindGroupLayout; 2],
  sampler: wgpu::Sampler,
  dry: DrySurface,
  pipelines: PipelineSet<WetPipelines>,
}

impl WetPass {
  /// What the puddled patch writes beside the light target, for the wet look, the reflections and combine to read: how
  /// much of the surface a puddle's clear coat of water covers, how much a puddle, the water's height over the ground
  /// in metres, and the variance of the ripples' tilt the patch's filtering folded away.
  pub(crate) const SURFACE: wgpu::TextureFormat = wgpu::TextureFormat::Rgba16Float;
  /// What both patches write beside the light target for combine: the gloss the reflections' wet reach added beyond
  /// the engine's own wetting, which the lights' specular leaves out, then, with puddles and where the reflections
  /// trace, the gloss a puddle's water gives, which it takes only as far as the water reflects; and the gloss the
  /// wetting added in all, which the anchored levels read a surface's dry gloss under and its water film by.
  pub(crate) const REACH: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8Unorm;

  /// # Errors
  ///
  /// Returns an error when a shader does not compose or compile.
  pub(crate) fn new(source: PipelineSource<'_>, view_layout: &wgpu::BindGroupLayout) -> XrfResult<Self> {
    let device: &wgpu::Device = source.device;

    let patch: wgpu::BindGroupLayout = WetPatchParameters::create_layout(device);
    let apply: wgpu::BindGroupLayout = WetApplyParameters::create_layout(device);
    let layouts: [wgpu::BindGroupLayout; 2] = [patch, apply];

    Ok(Self {
      dry: DrySurface::new(device),
      pipelines: PipelineSet::new(source.cache, Self::create_pipelines(source, view_layout, &layouts)?),
      sampler: device.create_sampler(&wgpu::SamplerDescriptor {
        label: Some("wet"),
        address_mode_u: wgpu::AddressMode::Repeat,
        address_mode_v: wgpu::AddressMode::Repeat,
        address_mode_w: wgpu::AddressMode::Repeat,
        mag_filter: wgpu::FilterMode::Linear,
        min_filter: wgpu::FilterMode::Linear,
        ..Default::default()
      }),
      view_layout: view_layout.clone(),
      layouts,
    })
  }

  /// Makes its pipelines again where the shader library was reloaded since (`PipelineSet::refresh`), keeping
  /// the last ones where a reload is refused.
  pub(crate) fn refresh(&mut self, source: PipelineSource<'_>) {
    if let Err(error) = self.pipelines.refresh(source.cache, || {
      Self::create_pipelines(source, &self.view_layout, &self.layouts)
    }) {
      log::error!("Wet surfaces rejected, wetting with the last ones: {error}");
    }
  }

  /// The level's surface where none is made.
  pub(crate) fn get_dry(&self) -> &DrySurface {
    &self.dry
  }

  /// The sampler the splash volume and the flow are read through, which the patch's parameters bind.
  pub(crate) fn get_sampler(&self) -> &wgpu::Sampler {
    &self.sampler
  }

  /// Draws one stage, the engine's or the puddled: the patches, bound by `P` as [`WetPatchParameters`], or a wet look,
  /// as [`WetApplyParameters`].
  pub(crate) fn record<P: PassParameters>(
    &self,
    context: &mut RasterContext<'_>,
    draw: WetDraw,
    view: &ViewBinding,
    parameters: &P,
  ) {
    context.bind(parameters);

    let pass: &mut wgpu::RenderPass<'static> = context.get_pass();

    pass.set_pipeline(self.pipelines.get(draw));
    pass.set_bind_group(0, &view.bind_group, &[]);
    pass.draw(0..3, 0..1);
  }

  /// Both looks' stages. The puddled patch writes the wet surface beside the light target; both, the wet reach's gloss
  /// last.
  fn create_pipelines(
    source: PipelineSource<'_>,
    view_layout: &wgpu::BindGroupLayout,
    [patch, apply]: &[wgpu::BindGroupLayout; 2],
  ) -> XrfResult<WetPipelines> {
    let create_patch = |entry: &'static str, formats: &[wgpu::TextureFormat]| {
      let targets: Vec<Option<wgpu::ColorTargetState>> = formats.iter().map(|format| Some((*format).into())).collect();

      create_fullscreen_pipeline_into(
        source,
        "frame/wet_patch",
        entry,
        &[Some(view_layout), Some(patch)],
        &targets,
      )
    };
    // The normal written over; on the albedo `blend(zero, srccolor)` on colour and `(one, one)` on alpha: the albedo
    // multiplied, the gloss added.
    let wetted: wgpu::ColorTargetState = wgpu::ColorTargetState {
      format: ViewTargets::ALBEDO,
      blend: Some(wgpu::BlendState {
        color: wgpu::BlendComponent {
          src_factor: wgpu::BlendFactor::Zero,
          dst_factor: wgpu::BlendFactor::Src,
          operation: wgpu::BlendOperation::Add,
        },
        alpha: wgpu::BlendComponent {
          src_factor: wgpu::BlendFactor::One,
          dst_factor: wgpu::BlendFactor::One,
          operation: wgpu::BlendOperation::Add,
        },
      }),
      write_mask: wgpu::ColorWrites::ALL,
    };
    let create_apply = |entry: &'static str| {
      create_fullscreen_pipeline_into(
        source,
        "frame/wet_apply",
        entry,
        &[Some(view_layout), Some(apply)],
        &[Some(ViewTargets::NORMAL.into()), Some(wetted.clone())],
      )
    };

    Ok(WetPipelines {
      patch: create_patch("fs_wet_patch", &[ViewTargets::LIGHT, Self::REACH])?,
      patch_puddled: create_patch(
        "fs_wet_patch_puddled",
        &[ViewTargets::LIGHT, Self::SURFACE, Self::REACH],
      )?,
      apply: create_apply("fs_wet_apply")?,
      apply_puddled: create_apply("fs_wet_apply_puddled")?,
    })
  }
}

/// The wet surfaces' pipelines: the patch, and the normal written back with the albedo and gloss wetted, each as the
/// engine's look draws it and as the puddled one does.
struct WetPipelines {
  patch: wgpu::RenderPipeline,
  patch_puddled: wgpu::RenderPipeline,
  apply: wgpu::RenderPipeline,
  apply_puddled: wgpu::RenderPipeline,
}

impl WetPipelines {
  fn get(&self, draw: WetDraw) -> &wgpu::RenderPipeline {
    match (draw.stage, draw.is_puddled) {
      (WetStage::Patch, false) => &self.patch,
      (WetStage::Patch, true) => &self.patch_puddled,
      (WetStage::Apply, false) => &self.apply,
      (WetStage::Apply, true) => &self.apply_puddled,
    }
  }
}
