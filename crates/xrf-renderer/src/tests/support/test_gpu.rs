use std::sync::{Mutex, MutexGuard, PoisonError};

use xrf_error::XrfResult;

use crate::context::gpu_context::GpuContext;
use crate::shader::shader_library::ShaderLibrary;
use crate::tests::support::test_context::get_test_pipelines;
use crate::tests::support::test_workers::create_workers;
use crate::thread::gpu::gpu_sources::GpuSources;
use crate::thread::gpu::gpu_state::GpuState;
use crate::thread::gpu::kept_pipelines::KeptPipelines;

/// Builds every pass on `context` from the shipped shaders, as at the renderer's start, over the tests' pipelines.
///
/// One is built at a time: built side by side, each would compile the pipelines the first one leaves for the rest.
pub(crate) fn build_test_gpu(context: GpuContext) -> XrfResult<GpuState> {
  static BUILDING: Mutex<()> = Mutex::new(());

  let _building: MutexGuard<'_, ()> = BUILDING.lock().unwrap_or_else(PoisonError::into_inner);
  let kept: KeptPipelines = KeptPipelines::unsaved(get_test_pipelines(&context));

  GpuState::new(
    context,
    kept,
    GpuSources {
      shaders: &ShaderLibrary::default(),
      workers: &create_workers(),
      derived_data: None,
    },
  )
}
