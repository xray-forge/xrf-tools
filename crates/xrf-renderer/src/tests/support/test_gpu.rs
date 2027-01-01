use std::sync::MutexGuard;

use xrf_error::XrfResult;
use xrf_renderer_features::ShaderLibrary;
use xrf_renderer_scene::GpuContext;
use xrf_renderer_scene::fixtures::test_context::{get_test_pipelines, lock_pass_build};
use xrf_renderer_scene::fixtures::test_workers::create_workers;

use crate::thread::gpu::gpu_build_inputs::GpuBuildInputs;
use crate::thread::gpu::gpu_state::GpuState;
use crate::thread::gpu::persistent_pipeline_cache::PersistentPipelineCache;

/// Builds every pass on `context` from the shipped shaders, as at the renderer's start, over the tests' pipelines.
pub(crate) fn build_test_gpu(context: GpuContext) -> XrfResult<GpuState> {
  let _building: MutexGuard<'_, ()> = lock_pass_build();
  let persistent_pipelines: PersistentPipelineCache = PersistentPipelineCache::in_memory(get_test_pipelines(&context));

  GpuState::new(
    context,
    persistent_pipelines,
    GpuBuildInputs {
      shaders: &ShaderLibrary::default(),
      workers: &create_workers(),
      derived_data: None,
    },
  )
}
