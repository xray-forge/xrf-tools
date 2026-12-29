use xrf_renderer_contract::{CameraView, RenderViewOptions};
use xrf_renderer_core::{GraphColorAttachment, GraphDeclaration, GraphDepthAttachment};

use crate::feature::scene::calibration::calibration_parameters::CalibrationParameters;
use crate::feature::scene::calibration::calibration_uniform::CalibrationUniform;
use crate::feature::view::level_passes::LevelPasses;
use crate::feature::view::view_feature::ViewFeature;
use crate::frame::targets::view_target_handles::ViewTargetHandles;
use crate::pass::view::view_binding::ViewBinding;

/// Calibration props of a view, placed ahead of the camera when first shown and kept there while it moves.
#[derive(Default)]
pub(crate) struct CalibrationFeature {
  props: Option<CalibrationUniform>,
}

impl CalibrationFeature {
  /// Places the props ahead of `camera` when first shown, and forgets them once hidden.
  pub(crate) fn prepare(&mut self, options: &RenderViewOptions, camera: &CameraView) {
    if !options.show.is_calibration_visible {
      self.props = None;
    } else if self.props.is_none() {
      self.props = Some(CalibrationUniform::new(camera.position, camera.get_look()));
    }
  }

  /// Declares the props' draw into the G-buffer over the scene; nothing while they are hidden.
  pub(crate) fn add_passes<'a>(
    &self,
    GraphDeclaration { graph, runtime, .. }: GraphDeclaration<'_, 'a>,
    passes: LevelPasses<'a>,
    view: &'a ViewBinding,
    targets: ViewTargetHandles,
  ) {
    let Some(props) = &self.props else {
      return;
    };
    let parameters: CalibrationParameters = CalibrationParameters {
      calibration: runtime.push_uniform(props),
    };

    targets
      .get_gbuffer()
      .into_iter()
      .fold(graph.add_raster_pass("calibration"), |builder, texture| {
        builder.color(GraphColorAttachment::new(texture, wgpu::LoadOp::Load))
      })
      .depth(GraphDepthAttachment::new(targets.depth, wgpu::LoadOp::Load))
      .parameters(&parameters)
      .record(move |context| passes.scene.calibration.record(context, view, &parameters));
  }
}

impl ViewFeature for CalibrationFeature {}
