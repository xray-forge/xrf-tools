use xrf_error::XrfResult;
use xrf_renderer_core::{PassParameters, PipelineSet, RasterContext};

use crate::feature::weather::wet::draw::wet_apply_parameters::WetApplyParameters;
use crate::feature::weather::wet::draw::wet_draw::WetDraw;
use crate::feature::weather::wet::draw::wet_patch_parameters::WetPatchParameters;
use crate::feature::weather::wet::wet_stage::WetStage;
use crate::frame::targets::view_targets::ViewTargets;
use crate::pass::build::fullscreen_pipeline::create_fullscreen_pipeline_into;
use crate::pass::build::pipeline_source::PipelineSource;
use crate::pass::view::view_binding::ViewBinding;

/// Wets the G-buffer before any light is drawn, as `draw_rain` does (`r3_rendertarget_draw_rain.cpp`).
///
/// The first stage writes the normals changed by the rain near the camera into the light target, which the sun clears
/// later. The second writes them back, darkens the albedo and raises the gloss by the wetness. With puddles the same
/// stages reach into the distance and gather puddles on terrain.
pub(crate) struct WetPass {
  view_layout: wgpu::BindGroupLayout,
  /// Bind group layouts of the patch, then of the apply stage.
  layouts: [wgpu::BindGroupLayout; 2],
  sampler: wgpu::Sampler,
  pipelines: PipelineSet<WetPipelines>,
}

impl WetPass {
  /// Format of the wet surface that the puddled patch writes for the wet look, the reflections and the combine.
  ///
  /// The channels are the cover of a puddle's clear coat of water, the cover of a puddle, the water's height over the
  /// ground in metres, and the variance of the ripples' tilt lost to map filtering.
  pub(crate) const SURFACE: wgpu::TextureFormat = wgpu::TextureFormat::Rgba16Float;
  /// Format of the gloss that both patches write for the combine.
  ///
  /// The first channel is the gloss that the reflections' wet reach adds beyond the engine's wetting, which the lights'
  /// specular leaves out. The second is the gloss of a puddle's water, with puddles and traced reflections, which
  /// counts only as far as the water reflects. The third is all the gloss added, by which the shared BRDF finds a
  /// surface's dry gloss and its water film. The fourth is how far rain has wetted the surface, by which it reflects as
  /// water at the authored levels.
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
      pipelines: PipelineSet::new(source.cache, Self::create_pipelines(source, view_layout, &layouts)?),
      sampler: device.create_sampler(&wgpu::SamplerDescriptor {
        label: Some("wet"),
        address_mode_u: wgpu::AddressMode::Repeat,
        address_mode_v: wgpu::AddressMode::Repeat,
        address_mode_w: wgpu::AddressMode::Repeat,
        mag_filter: wgpu::FilterMode::Linear,
        min_filter: wgpu::FilterMode::Linear,
        mipmap_filter: wgpu::MipmapFilterMode::Linear,
        ..Default::default()
      }),
      view_layout: view_layout.clone(),
      layouts,
    })
  }

  /// Rebuilds the pipelines after a shader library reload (`PipelineSet::refresh`), keeping the last ones when the
  /// rebuild fails.
  pub(crate) fn refresh(&mut self, source: PipelineSource<'_>) {
    if let Err(error) = self.pipelines.refresh(source.cache, || {
      Self::create_pipelines(source, &self.view_layout, &self.layouts)
    }) {
      log::error!("Wet surfaces rejected, wetting with the last ones: {error}");
    }
  }

  /// Returns the sampler of the splash volume and the flow, which the patch's parameters bind.
  pub(crate) fn get_sampler(&self) -> &wgpu::Sampler {
    &self.sampler
  }

  /// Draws one stage of either look, with `P` as [`WetPatchParameters`] or [`WetApplyParameters`].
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

  /// Creates the pipelines of both looks. The puddled patch also writes the wet surface, and both write the wet reach's
  /// gloss last.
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
    // The normal is replaced. The albedo blends its colour `(zero, srccolor)`, a multiplication, and its alpha
    // `(one, one)`, which adds the gloss.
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

/// Pipelines of the wet surfaces: the patch and the apply stage, each with the engine's look and the puddled one.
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
