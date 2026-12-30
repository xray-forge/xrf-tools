use std::sync::{Mutex, MutexGuard, PoisonError};

use xrf_error::XrfResult;

use crate::context::gpu_context::GpuContext;
use crate::shader::shader_library::ShaderLibrary;
use crate::tests::support::test_context::get_test_pipelines;
use crate::tests::support::test_workers::create_workers;
use crate::thread::gpu::gpu_build_inputs::GpuBuildInputs;
use crate::thread::gpu::gpu_state::GpuState;
use crate::thread::gpu::persistent_pipeline_cache::PersistentPipelineCache;

/// Waits for a test's turn to build every pass over the tests' pipelines, held until the returned guard is dropped.
///
/// Built side by side, each would compile the pipelines the first one leaves for the rest.
pub(crate) fn lock_pass_build() -> MutexGuard<'static, ()> {
  static BUILDING: Mutex<()> = Mutex::new(());

  BUILDING.lock().unwrap_or_else(PoisonError::into_inner)
}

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
