use xrf_math::glam::Mat4;
use xrf_renderer_contract::{RenderAmbientOcclusionSettings, RenderViewOptions};
use xrf_renderer_core::{GraphColorAttachment, GraphDeclaration, UniformBinding};

use crate::feature::lighting::ambient_occlusion::ambient_occlusion_parameters::AmbientOcclusionParameters;
use crate::feature::lighting::ambient_occlusion::ambient_occlusion_stage::AmbientOcclusionStage;
use crate::feature::lighting::ambient_occlusion::ambient_occlusion_uniform::AmbientOcclusionUniform;
use crate::feature::view::level_passes::LevelPasses;
use crate::feature::view::view_feature::ViewFeature;
use crate::frame::targets::view_target_handles::ViewTargetHandles;
use crate::pass::view::view_binding::ViewBinding;

/// Ambient occlusion at half the frame's size, which combine multiplies the hemisphere and ambient light by.
///
/// It runs GTAO's own search and denoise; VBAO and RTAO run in the bitmask search instead.
#[derive(Default)]
pub(crate) struct AmbientOcclusionFeature {
  settings: RenderAmbientOcclusionSettings,
  /// Whether the view draws the occlusion: it is lit, solid and asked for.
  is_drawn: bool,
  uniform: AmbientOcclusionUniform,
}

impl AmbientOcclusionFeature {
  /// Prepares this frame's occlusion for a search target of `size`, half the frame's, seen through `projection`.
  pub(crate) fn prepare(&mut self, options: &RenderViewOptions, projection: Mat4, size: (u32, u32)) {
    self.settings = options.features.ambient_occlusion;
    self.is_drawn = options.mode.is_lit && !options.mode.is_wireframe && self.settings.is_enabled;
    self.uniform = AmbientOcclusionUniform::new(&self.settings, projection, size);
  }

  /// Returns whether the view draws ambient occlusion this frame, by any method.
  pub(crate) fn is_drawn(&self) -> bool {
    self.is_drawn
  }

  pub(crate) fn get_settings(&self) -> &RenderAmbientOcclusionSettings {
    &self.settings
  }

  /// Adds GTAO's search and its two denoise passes, which leave the result in the first occlusion target.
  ///
  /// Adds nothing when the occlusion is not drawn or comes from the bitmask search.
  pub(crate) fn add_passes<'a>(
    &self,
    GraphDeclaration { graph, runtime, .. }: GraphDeclaration<'_, 'a>,
    passes: LevelPasses<'a>,
    view: &'a ViewBinding,
    targets: ViewTargetHandles,
  ) {
    if !self.is_drawn || !self.settings.is_gtao() {
      return;
    }

    let occlusion: UniformBinding<AmbientOcclusionUniform> = runtime.push_uniform(&self.uniform);

    for stage in AmbientOcclusionStage::ALL {
      let (read, written): (usize, usize) = stage.get_targets();

      // Each denoise reads the target it does not draw into, with the normals and the depth.
      let parameters: AmbientOcclusionParameters = AmbientOcclusionParameters {
        normal_target: targets.normal,
        depth_target: targets.depth,
        occlusion,
        // The search reads no source, but its layout needs one bound.
        source: if stage == AmbientOcclusionStage::Search {
          targets.nothing
        } else {
          targets.occlusion[1 - read]
        },
      };

      graph
        .add_raster_pass(stage.get_name())
        .parameters(&parameters)
        .color(GraphColorAttachment::new(
          targets.occlusion[written],
          wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT),
        ))
        .record(move |context| {
          passes
            .lighting
            .ambient_occlusion
            .record(context, stage, view, &parameters);
        });
    }
  }
}

impl ViewFeature for AmbientOcclusionFeature {}
