use xrf_renderer_core::{GraphColorAttachment, GraphDeclaration, GraphTexture, GraphTextureDescriptor, UniformBinding};

use crate::contract::feature::image::resolve::render_antialiasing::RenderAntialiasing;
use crate::contract::view::output::render_debug_view::RenderDebugView;
use crate::feature::image::antialiasing::antialiasing_uniform::AntialiasingUniform;
use crate::feature::image::antialiasing::fxaa_parameters::FxaaParameters;
use crate::feature::image::antialiasing::smaa_parameters::SmaaParameters;
use crate::feature::image::antialiasing::smaa_pass::SmaaPass;
use crate::feature::image::antialiasing::smaa_stage::SmaaStage;
use crate::feature::view::view_feature::ViewFeature;
use crate::frame::targets::view_targets::ViewTargets;
use crate::pass::level_passes::LevelPasses;
use crate::scene::level::view::view_prepare::ViewPrepare;

/// The antialiasing pass over the frame as drawn, FXAA or SMAA, while one smooths it.
#[derive(Default)]
pub(crate) struct AntialiasingFeature {
  mode: Option<RenderAntialiasing>,
  /// What its passes read: whether the frame holds linear light.
  uniform: AntialiasingUniform,
}

impl AntialiasingFeature {
  /// Takes this frame's antialiasing, where the antialiasing asked for is FXAA or SMAA and the view shows its final
  /// frame; SMAA whose lookup textures could not be read smooths as FXAA does, which needs none.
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

  /// The pass antialiasing the frame, where one does.
  pub(crate) fn get_mode(&self) -> Option<RenderAntialiasing> {
    self.mode
  }

  /// Adds the antialiasing of `frame`, `width` by `height`, answering the target holding the smoothed frame; the frame
  /// itself where nothing smooths it.
  pub(crate) fn add_passes<'a>(
    &self,
    GraphDeclaration {
      graph,
      bindings,
      runtime,
    }: GraphDeclaration<'_, 'a>,
    passes: LevelPasses<'a>,
    frame: GraphTexture,
    (width, height): (u32, u32),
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
        let [area, search, empty] = pass.get_lookups();
        let [area, search] = [("smaa area", area), ("smaa search", search)]
          .map(|(label, view)| bindings.import_view(&mut *graph, label, view));
        // Each stage reads an empty texture where it would read what it writes or what comes after it.
        let [no_edges, no_weights] =
          ["smaa no edges", "smaa no weights"].map(|label| bindings.import_view(&mut *graph, label, empty));
        let [linear_sampler, point_sampler] = pass.get_samplers();

        for (stage, ((edges_texture, weights_texture), written)) in SmaaStage::ALL.into_iter().zip([
          ((no_edges, no_weights), edges),
          ((edges, no_weights), weights),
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

impl ViewFeature for AntialiasingFeature {
  fn release(&mut self) {
    *self = Self::default();
  }
}
