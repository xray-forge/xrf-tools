use xrf_renderer_contract::RenderViewOptions;
use xrf_renderer_core::{GraphColorAttachment, GraphDeclaration, GraphTexture, GraphTextureDescriptor, UniformBinding};

use crate::feature::image::resolve::resolve_decisions::ResolveDecisions;
use crate::feature::tracing::sun_trace::sun_trace_parameters::SunTraceParameters;
use crate::feature::tracing::sun_trace::sun_trace_pass::SunTracePass;
use crate::feature::tracing::sun_trace::sun_trace_uniform::SunTraceUniform;
use crate::feature::tracing::view_tlas::traced_scene::TracedScene;
use crate::feature::view::frame_lighting::lighting_uniform::LightingUniform;
use crate::feature::view::level_passes::LevelPasses;
use crate::feature::view::view_feature::ViewFeature;
use crate::frame::targets::view_target_handles::ViewTargetHandles;
use crate::pass::view::view_binding::ViewBinding;

/// Traced sun shadow, which replaces the cascades when DLSS ray reconstruction resolves a lit, solid frame and the
/// scene's trace is built. It traces one ray a pixel towards the sun's disc and is not denoised here.
#[derive(Default)]
pub(crate) struct SunTraceFeature {
  /// Whether it traces this frame, provided the scene's trace exists.
  is_traced: bool,
  uniform: SunTraceUniform,
}

impl SunTraceFeature {
  /// Prepares this frame's trace towards the sun of `lighting` when `resolve` chose DLSS ray reconstruction, with the
  /// noise it decided.
  pub(crate) fn prepare(&mut self, options: &RenderViewOptions, lighting: &LightingUniform, resolve: ResolveDecisions) {
    self.is_traced = Self::is_asked(options, lighting, resolve);
    self.uniform = SunTraceUniform::new(
      lighting.to_sun,
      resolve.noise_frame,
      options.features.grass.foliage.get_shadow_strength(),
    );
  }

  /// Returns whether a view traces the sun's shadow, provided the scene's trace exists: under DLSS ray reconstruction,
  /// lit and solid, with a sun that has a colour.
  pub(crate) fn is_asked(options: &RenderViewOptions, lighting: &LightingUniform, resolve: ResolveDecisions) -> bool {
    resolve.is_ray_reconstructed && options.mode.is_lit && !options.mode.is_wireframe && lighting.is_sunlit()
  }

  /// Declares the trace and returns the sun's visibility at each pixel. Returns `None` when it does not run this frame
  /// or the scene's trace is not built, and the cascades then shadow the frame.
  pub(crate) fn add_passes<'a>(
    &self,
    GraphDeclaration { graph, runtime, .. }: GraphDeclaration<'_, 'a>,
    passes: LevelPasses<'a>,
    view: &'a ViewBinding,
    targets: ViewTargetHandles,
    traced: Option<TracedScene<'a>>,
  ) -> Option<GraphTexture> {
    let TracedScene { trace, textures } = traced.filter(|_| self.is_traced)?;
    let sun_trace: UniformBinding<SunTraceUniform> = runtime.push_uniform(&self.uniform);
    let (width, height) = targets.size;
    let seen: GraphTexture = graph.create_texture(GraphTextureDescriptor::new_2d(
      "sun traced",
      width,
      height,
      SunTracePass::FORMAT,
    ));
    let parameters: SunTraceParameters = SunTraceParameters {
      normal_target: targets.normal,
      material_target: targets.material,
      depth_target: targets.depth,
      sun_trace,
    };

    graph
      .add_raster_pass("sun trace")
      .parameters(&parameters)
      .parameters(&trace)
      .color(GraphColorAttachment::new(seen, wgpu::LoadOp::Clear(wgpu::Color::WHITE)))
      .record(move |context| {
        passes
          .tracing
          .sun_trace
          .record(context, view, &parameters, &trace, textures);
      });

    Some(seen)
  }
}

impl ViewFeature for SunTraceFeature {}
