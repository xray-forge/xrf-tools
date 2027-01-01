use std::sync::{Arc, MutexGuard};

use xrf_error::XrfResult;
use xrf_renderer_core::PipelineCache;
use xrf_renderer_scene::fixtures::test_context::{get_test_pipelines, lock_pass_build};
use xrf_renderer_scene::fixtures::test_workers::create_workers;
use xrf_renderer_scene::{GpuContext, TextureCache};

use crate::feature::view::feature_passes::FeaturePasses;
use crate::feature::view::level_passes::LevelPasses;
use crate::pass::build::pipeline_source::PipelineSource;
use crate::shader::shader_library::ShaderLibrary;

/// Every feature's passes on a test's device, with the textures they draw.
pub(crate) struct TestPasses {
  pub context: GpuContext,
  pub textures: TextureCache,
  pub passes: FeaturePasses,
  pipelines: Arc<PipelineCache>,
}

impl TestPasses {
  /// Builds the passes on `context` from the shipped shaders, over the tests' pipelines.
  pub(crate) fn build(context: GpuContext) -> XrfResult<Self> {
    let _building: MutexGuard<'_, ()> = lock_pass_build();
    let pipelines: Arc<PipelineCache> = get_test_pipelines(&context);
    let textures: TextureCache = TextureCache::new(&context.device, &context.queue, &create_workers());
    let source: PipelineSource<'_> = PipelineSource {
      cache: &pipelines,
      device: &context.device,
      shaders: &ShaderLibrary::default(),
    };

    Ok(Self {
      passes: FeaturePasses::new(source, &context.queue, textures.get_layout())?,
      context,
      textures,
      pipelines,
    })
  }

  /// Returns the passes of a level's frame, whose units create pipelines from `shaders`.
  pub(crate) fn get_level_passes<'a>(&'a self, shaders: &'a ShaderLibrary) -> LevelPasses<'a> {
    self.passes.get_level_passes(PipelineSource {
      cache: &self.pipelines,
      device: &self.context.device,
      shaders,
    })
  }
}
