use xrf_renderer_contract::RenderAntialiasing;
use xrf_renderer_core::{GraphDeclaration, GraphTexture};

use crate::feature::image::antialiasing::antialiasing_feature::AntialiasingFeature;
use crate::feature::image::camera::camera_feature::CameraFeature;
use crate::feature::image::image_chain::ImageChain;
use crate::feature::view::level_passes::LevelPasses;
use crate::feature::view::view_prepare::ViewPrepare;
use crate::feature::view::view_units::view_units;
use crate::frame::targets::view_target_handles::ViewTargetHandles;

/// Units that only take part in turning a view's frame into its shown image: the antialiasing before the resolve, and
/// the camera effects over the resolved image.
#[derive(Default)]
pub(crate) struct ImageStage {
  antialiasing: AntialiasingFeature,
  camera: CameraFeature,
}

impl ImageStage {
  /// Prepares this frame's antialiasing and camera effects from the view's options.
  pub(crate) fn prepare(&mut self, frame: &ViewPrepare<'_>) {
    self.antialiasing.prepare(frame);
    self.camera.prepare(frame.passes, frame.options, frame.view);
  }

  /// Returns the active antialiasing pass, if any.
  pub(crate) fn get_antialiasing(&self) -> Option<RenderAntialiasing> {
    self.antialiasing.get_mode()
  }

  /// Returns whether the camera effects may be drawn over the resolved image this frame.
  pub(crate) fn is_drawn_over_resolved(&self) -> bool {
    self.camera.is_drawn()
  }

  /// Adds the antialiasing of the view's scene and returns the smoothed frame, or the scene when none is active.
  pub(crate) fn add_antialiasing<'a>(
    &self,
    GraphDeclaration {
      graph,
      bindings,
      runtime,
    }: GraphDeclaration<'_, 'a>,
    passes: LevelPasses<'a>,
    handles: ViewTargetHandles,
  ) -> GraphTexture {
    self
      .antialiasing
      .add_passes(GraphDeclaration::new(graph, bindings, runtime), passes, handles)
  }

  /// Adds the camera effects over the resolved image of `chain`, reading the drawn depth and motion of `handles`, and
  /// returns the chain with the result, so no history carries them.
  pub(crate) fn add_over_resolved<'a>(
    &'a self,
    GraphDeclaration {
      graph,
      bindings,
      runtime,
    }: GraphDeclaration<'_, 'a>,
    passes: LevelPasses<'a>,
    handles: ViewTargetHandles,
    chain: ImageChain,
  ) -> ImageChain {
    chain.lay(
      self
        .camera
        .add_passes(GraphDeclaration::new(graph, bindings, runtime), passes, handles, chain),
    )
  }
}

view_units!(ImageStage { antialiasing, camera });
