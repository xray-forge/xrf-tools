use xrf_renderer_core::{GraphColorAttachment, GraphDeclaration, GraphTexture, GraphTextureDescriptor};

use crate::feature::lighting::bitmask::vbao::vbao_pass::VbaoPass;
use crate::feature::tracing::rtgi::rtgi_output::RtgiOutput;
use crate::feature::tracing::rtgi::rtgi_parameters::RtgiParameters;
use crate::feature::tracing::rtgi::rtgi_pass::RtgiPass;
use crate::feature::tracing::rtgi::rtgi_uniform::RtgiUniform;
use crate::feature::tracing::view_tlas::traced_scene::TracedScene;
use crate::feature::view::record::view_record::ViewRecord;
use crate::feature::view::view_feature::ViewFeature;
use crate::feature::weather::sky::sky_parameters::SkyParameters;

/// Traced indirect light, which replaces the screen-space bounce when DLSS ray reconstruction denoises the frame and
/// the bitmask search gathers light. It traces one ray a pixel at the frame's size.
#[derive(Default)]
pub(crate) struct RtgiFeature {
  /// Whether it traces this frame, provided the scene's trace exists.
  is_asked: bool,
  uniform: RtgiUniform,
}

impl RtgiFeature {
  /// Prepares this frame's trace at the light's `intensity`, with its noise turned by `noise_frame`. The intensity is
  /// `None` when nothing is traced: without its pass, DLSS ray reconstruction or a bitmask search that gathers light.
  pub(crate) fn prepare(&mut self, intensity: Option<f32>, noise_frame: u32) {
    self.is_asked = intensity.is_some();
    self.uniform = RtgiUniform::new(noise_frame, intensity.unwrap_or_default());
  }

  /// Returns whether RTGI is on and traces this frame; `traced` is `None` when the scene's trace is not built.
  pub(crate) fn is_traced(&self, traced: Option<&TracedScene<'_>>) -> bool {
    self.is_asked && traced.is_some()
  }

  /// Declares the trace when it runs this frame and the scene's trace is built, with the sky's group for the rays that
  /// miss. Returns the light and the distance each ray went.
  pub(crate) fn add_passes<'a>(
    &self,
    GraphDeclaration { graph, runtime, .. }: GraphDeclaration<'_, 'a>,
    ViewRecord {
      passes,
      view,
      handles: targets,
      lit,
      ..
    }: ViewRecord<'a>,
    sky: SkyParameters<'a>,
    traced: Option<TracedScene<'a>>,
  ) -> Option<RtgiOutput> {
    let TracedScene { trace, textures } = traced.filter(|_| self.is_asked)?;
    let (width, height) = targets.size;
    let light: GraphTexture = graph.create_texture(GraphTextureDescriptor::new_2d(
      "RTGI output",
      width,
      height,
      VbaoPass::LIGHT,
    ));
    let hits: GraphTexture = graph.create_texture(GraphTextureDescriptor::new_2d(
      "RTGI hits",
      width,
      height,
      RtgiPass::HITS,
    ));
    let parameters: RtgiParameters<'a> = RtgiParameters {
      normal_target: targets.normal,
      depth_target: targets.depth,
      material_target: targets.material,
      lighting: lit.lighting,
      material_lut: lit.material_lut,
      lut_sampler: lit.lut_sampler,
      indirect: runtime.push_uniform(&self.uniform),
    };

    graph
      .add_raster_pass("RTGI")
      .parameters(&parameters)
      .parameters(&sky)
      .parameters(&trace)
      .color(GraphColorAttachment::new(
        light,
        wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT),
      ))
      .color(GraphColorAttachment::new(
        hits,
        wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT),
      ))
      .record(move |context| {
        passes
          .tracing
          .rtgi
          .record(context, view, &parameters, &sky, &trace, textures);
      });

    Some(RtgiOutput { light, hits })
  }
}

impl ViewFeature for RtgiFeature {}
