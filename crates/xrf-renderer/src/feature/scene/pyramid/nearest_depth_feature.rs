use xrf_renderer_core::{GraphDeclaration, GraphTexture};

use crate::feature::scene::pyramid::pyramid_reduction::PyramidReduction;
use crate::feature::view::level_passes::LevelPasses;
use crate::feature::view::view_feature::ViewFeature;
use crate::frame::targets::depth_pyramid::DepthPyramid;

/// Pyramid of the frame's nearest depth after every opaque kind and the grass have drawn. The screen-space reflections
/// and the water walk their rays over it, and it exists only while either does.
#[derive(Default)]
pub(crate) struct NearestDepthFeature {
  pyramid: Option<DepthPyramid>,
}

impl NearestDepthFeature {
  /// Name of the pass that reduces the frame's depth into the pyramid.
  pub(crate) const PASS: &'static str = "nearest depth pyramid";

  /// Sizes the pyramid to a frame drawn at `drawn` while rays walk it (`is_walked`), and drops it otherwise.
  pub(crate) fn prepare(&mut self, device: &wgpu::Device, (width, height): (u32, u32), is_walked: bool) {
    if !is_walked {
      self.pyramid = None;

      return;
    }

    if !self
      .pyramid
      .as_ref()
      .is_some_and(|pyramid| (pyramid.width, pyramid.height) == (width, height))
    {
      self.pyramid = Some(DepthPyramid::new_nearest(
        device,
        width,
        height,
        DepthPyramid::RAY_LEVELS,
      ));
    }
  }

  /// Reduces the frame's current `depth` into the pyramid and returns it, or `None` where there is none.
  pub(crate) fn add_passes<'a>(
    &'a self,
    GraphDeclaration { graph, bindings, .. }: GraphDeclaration<'_, 'a>,
    passes: LevelPasses<'a>,
    depth: GraphTexture,
  ) -> Option<GraphTexture> {
    let pyramid: &'a DepthPyramid = self.pyramid.as_ref()?;

    passes.scene.pyramid.add_passes(
      &mut *graph,
      &mut *bindings,
      Self::PASS,
      (pyramid, depth),
      PyramidReduction::Nearest,
    );

    Some(bindings.import_view(graph, Self::PASS, &pyramid.view))
  }
}

impl ViewFeature for NearestDepthFeature {}
