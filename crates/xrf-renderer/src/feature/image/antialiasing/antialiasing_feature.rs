use xrf_renderer_contract::{RenderAntialiasing, RenderDebugView};
use xrf_renderer_core::{GraphColorAttachment, GraphDeclaration, GraphTexture, GraphTextureDescriptor, UniformBinding};

use crate::feature::image::antialiasing::antialiasing_uniform::AntialiasingUniform;
use crate::feature::image::antialiasing::fxaa_parameters::FxaaParameters;
use crate::feature::image::antialiasing::smaa_parameters::SmaaParameters;
use crate::feature::image::antialiasing::smaa_pass::SmaaPass;
use crate::feature::image::antialiasing::smaa_stage::SmaaStage;
use crate::feature::view::level_passes::LevelPasses;
use crate::feature::view::view_feature::ViewFeature;
use crate::feature::view::view_prepare::ViewPrepare;
use crate::frame::targets::view_target_handles::ViewTargetHandles;
use crate::frame::targets::view_targets::ViewTargets;

/// Antialiasing pass over the drawn frame, FXAA or SMAA, while one is on.
#[derive(Default)]
pub(crate) struct AntialiasingFeature {
  mode: Option<RenderAntialiasing>,
  /// Uniform telling whether the frame holds linear light.
  uniform: AntialiasingUniform,
}

impl AntialiasingFeature {
  /// Selects this frame's antialiasing: FXAA or SMAA, when requested and the view shows its final frame.
  ///
  /// SMAA falls back to FXAA when its lookup textures could not be read.
  pub(crate) fn prepare(&mut self, &ViewPrepare { passes, options, .. }: &ViewPrepare<'_>) {
    let is_shown: bool = options.mode.debug_view == RenderDebugView::Final;

    self.uniform = AntialiasingUniform {
      linear: f32::from(u8::from(options.is_scene_linear())),
    };

    let mode: RenderAntialiasing = options.features.antialiasing;
    let mode: RenderAntialiasing = match (mode, passes.image.smaa.as_ref()) {
      (RenderAntialiasing::Smaa, None) => RenderAntialiasing::Fxaa,
      _ => mode,
    };

    self.mode = (is_shown && matches!(mode, RenderAntialiasing::Fxaa | RenderAntialiasing::Smaa)).then_some(mode);
  }

  /// Returns the active antialiasing, if any.
  pub(crate) fn get_mode(&self) -> Option<RenderAntialiasing> {
    self.mode
  }

  /// Adds the antialiasing of the view's scene and returns the smoothed target, or the scene itself when none is
  /// active.
  pub(crate) fn add_passes<'a>(
    &self,
    GraphDeclaration {
      graph,
      bindings,
      runtime,
    }: GraphDeclaration<'_, 'a>,
    passes: LevelPasses<'a>,
    ViewTargetHandles {
      size: (width, height),
      scene: frame,
      nothing,
      ..
    }: ViewTargetHandles,
  ) -> GraphTexture {
    let Some(mode) = self.mode else {
      return frame;
    };
    let antialiasing: UniformBinding<AntialiasingUniform> = runtime.push_uniform(&self.uniform);
    let sized =
      |label: &'static str, format: wgpu::TextureFormat| GraphTextureDescriptor::new_2d(label, width, height, format);
    let target: GraphTexture = graph.create_texture(sized("smoothed", ViewTargets::SCENE));

    match (mode, passes.image.smaa.as_ref()) {
      (RenderAntialiasing::Smaa, Some(pass)) => {
        let edges: GraphTexture = graph.create_texture(sized("smaa edges", SmaaPass::TARGET_FORMAT));
        let weights: GraphTexture = graph.create_texture(sized("smaa weights", SmaaPass::TARGET_FORMAT));
        let [area, search] = pass.get_lookups();
        let [area, search] = [("smaa area", area), ("smaa search", search)]
          .map(|(label, view)| bindings.import_view(&mut *graph, label, view));
        let [linear_sampler, point_sampler] = pass.get_samplers();

        // A stage gets an empty texture in place of one it writes or that a later stage writes.
        for (stage, ((edges_texture, weights_texture), written)) in SmaaStage::ALL.into_iter().zip([
          ((nothing, nothing), edges),
          ((edges, nothing), weights),
          ((edges, weights), target),
        ]) {
          let parameters: SmaaParameters<'_> = SmaaParameters {
            source: frame,
            antialiasing,
            edges_texture,
            weights_texture,
            area_texture: area,
            search_texture: search,
            linear_sampler,
            point_sampler,
          };

          graph
            .add_raster_pass(stage.get_name())
            .parameters(&parameters)
            .color(GraphColorAttachment::new(
              written,
              wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT),
            ))
            .record(move |context| pass.record(context, stage, &parameters));
        }
      }
      _ => {
        let parameters: FxaaParameters<'_> = FxaaParameters {
          frame,
          antialiasing,
          frame_sampler: passes.image.fxaa.get_sampler(),
        };

        graph
          .add_raster_pass("fxaa")
          .parameters(&parameters)
          .color(GraphColorAttachment::new(
            target,
            wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT),
          ))
          .record(move |context| passes.image.fxaa.record(context, &parameters));
      }
    }

    target
  }
}

impl ViewFeature for AntialiasingFeature {}
