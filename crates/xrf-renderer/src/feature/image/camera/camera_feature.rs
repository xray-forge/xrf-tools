use xrf_renderer_contract::{CameraView, RenderCameraSettings, RenderDebugView, RenderViewOptions};
use xrf_renderer_core::{
  GraphColorAttachment, GraphDeclaration, GraphTexture, GraphTextureDescriptor, LazyPipeline, UniformBinding,
};

use crate::feature::image::camera::camera_effects_parameters::CameraEffectsParameters;
use crate::feature::image::camera::camera_effects_pass::CameraEffectsPass;
use crate::feature::image::camera::camera_effects_stage::CameraEffectsStage;
use crate::feature::image::camera::camera_effects_uniform::CameraEffectsUniform;
use crate::feature::image::camera::camera_frame::CameraFrame;
use crate::feature::image::image_chain::ImageChain;
use crate::feature::image::resolve::resolve_sizes::ResolveSizes;
use crate::feature::view::level_passes::LevelPasses;
use crate::feature::view::view_feature::ViewFeature;
use crate::frame::jitter_guard::JitterGuard;
use crate::frame::targets::view_target_handles::ViewTargetHandles;

/// Camera effects over the resolved frame (`RenderCameraSettings`): depth of field, then motion blur, then the lens.
///
/// They are drawn for a lit view that shows the finished frame with at least one of them on. Film grain is added by the
/// present pass.
#[derive(Default)]
pub(crate) struct CameraFeature {
  /// Inputs of this frame's effects; `None` when nothing is drawn.
  frame: Option<CameraFrame>,
  /// Pipelines of the stages, requested on first use but built when the renderer starts (`ImagePasses::new`).
  pipelines: LazyPipeline<[wgpu::RenderPipeline; CameraEffectsStage::COUNT]>,
}

impl CameraFeature {
  /// Selects this frame's effects from `options` as seen through `view`.
  ///
  /// The pipelines are requested when effects are drawn and the cache has changed.
  pub(crate) fn prepare(&mut self, passes: LevelPasses<'_>, options: &RenderViewOptions, view: &CameraView) {
    let settings: &RenderCameraSettings = &options.features.camera;
    let is_drawn: bool = options.mode.is_lit
      && !options.mode.is_wireframe
      && options.mode.debug_view == RenderDebugView::Final
      && (settings.is_blurred() || settings.is_vignetted || settings.is_aberrated);

    self.frame = None;

    if is_drawn {
      let pass: &CameraEffectsPass = &passes.image.camera_effects;

      if let Err(error) = self
        .pipelines
        .ask(passes.pipelines.cache, || pass.get_pipelines(passes.pipelines))
      {
        log::error!("Camera effects rejected, showing with the last ones: {error}");
      }

      self.frame = self.pipelines.get().map(|_| CameraFrame {
        settings: *settings,
        view: *view,
      });
    }
  }

  /// Returns whether effects are on this frame; one that is on may still draw nothing.
  pub(crate) fn is_drawn(&self) -> bool {
    self.frame.is_some()
  }

  /// Adds the effects over the resolved image of `chain` and returns the result, or `None` when nothing is drawn.
  ///
  /// Distance and motion are read from the drawn `depth` and `handles.motion`.
  pub(crate) fn add_passes<'a>(
    &'a self,
    GraphDeclaration { graph, runtime, .. }: GraphDeclaration<'_, 'a>,
    passes: LevelPasses<'a>,
    handles: ViewTargetHandles,
    ImageChain {
      shown,
      shown_size: size,
      ..
    }: ImageChain,
  ) -> Option<GraphTexture> {
    let CameraFrame { settings, view } = self.frame.as_ref()?;
    let pipelines: &[wgpu::RenderPipeline; CameraEffectsStage::COUNT] = self.pipelines.get()?;
    let uniform: CameraEffectsUniform = CameraEffectsUniform::new(
      settings,
      view,
      ResolveSizes {
        render: handles.size,
        display: size,
      },
    );

    // Effects that are on may still draw nothing, such as depth of field with parallel rays.
    if !uniform.is_focused() && !uniform.is_motion_blurred() && !uniform.is_lensed() {
      return None;
    }

    let pass: &'a CameraEffectsPass = &passes.image.camera_effects;
    let camera_effects: UniformBinding<CameraEffectsUniform> = runtime.push_uniform(&uniform);
    let per = |tile: u32| (size.0.div_ceil(tile), size.1.div_ceil(tile));
    // Adds one stage that reads `source`, `beside`, `tiles` and the `inputs`, and returns its target of `target`
    // texels.
    let mut add = |stage: CameraEffectsStage,
                   (source, beside, tiles): (GraphTexture, GraphTexture, GraphTexture),
                   inputs: GraphTexture,
                   (width, height): (u32, u32)| {
      let written: GraphTexture = graph.create_texture(GraphTextureDescriptor::new_2d(
        stage.get_pass(),
        width.max(1),
        height.max(1),
        CameraEffectsPass::TARGET,
      ));
      let parameters: CameraEffectsParameters<'_> = CameraEffectsParameters {
        camera_effects,
        source,
        beside,
        inputs,
        tiles,
        source_sampler: pass.get_sampler(),
        depth_target: handles.depth,
        motion_target: handles.motion,
      };

      // The inputs stage reads depth, including the water's, and motion over the drawn texels around each shown pixel,
      // and keeps the nearest and the longest; the other stages share its layout and read neither.
      graph
        .add_raster_pass(stage.get_pass())
        .tag(JitterGuard::READS_DEPTH)
        .tag(JitterGuard::READS_DEPTH_WITH_WATER)
        .tag(JitterGuard::READS_MOTION)
        .parameters(&parameters)
        .color(GraphColorAttachment::new(
          written,
          wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT),
        ))
        .record(move |context| pass.record(context, &pipelines[stage.get_index()], &parameters));

      written
    };
    let mut image: GraphTexture = shown;
    // Only the blurs read the inputs; the image takes their place when neither is drawn.
    let inputs: GraphTexture = if uniform.is_focused() || uniform.is_motion_blurred() {
      add(CameraEffectsStage::Inputs, (shown, shown, shown), shown, size)
    } else {
      shown
    };

    if uniform.is_focused() {
      let reduced: GraphTexture = add(CameraEffectsStage::FocusReduce, (image, image, image), inputs, per(2));
      let tiles_size: (u32, u32) = per(CameraEffectsUniform::FOCUS_TILE);
      let tiles: GraphTexture = add(
        CameraEffectsStage::FocusTiles,
        (reduced, reduced, reduced),
        inputs,
        tiles_size,
      );
      let dilated: GraphTexture = add(
        CameraEffectsStage::FocusDilate,
        (tiles, tiles, tiles),
        inputs,
        tiles_size,
      );
      let gathered: GraphTexture = add(
        CameraEffectsStage::FocusGather,
        (reduced, reduced, dilated),
        inputs,
        per(2),
      );

      image = add(CameraEffectsStage::FocusCombine, (image, gathered, image), inputs, size);
    }

    if uniform.is_motion_blurred() {
      let blocks: GraphTexture = add(
        CameraEffectsStage::MotionReduce,
        (image, image, image),
        inputs,
        per(CameraEffectsUniform::MOTION_BLOCK),
      );
      let tiles_size: (u32, u32) = per(uniform.get_motion_tile_size());
      let tiles: GraphTexture = add(
        CameraEffectsStage::MotionTiles,
        (blocks, blocks, blocks),
        inputs,
        tiles_size,
      );
      let neighbours: GraphTexture = add(
        CameraEffectsStage::MotionNeighbours,
        (tiles, tiles, tiles),
        inputs,
        tiles_size,
      );

      image = add(CameraEffectsStage::MotionBlur, (image, image, neighbours), inputs, size);
    }

    if uniform.is_lensed() {
      image = add(CameraEffectsStage::Lens, (image, image, image), inputs, size);
    }

    Some(image)
  }
}

impl ViewFeature for CameraFeature {}
