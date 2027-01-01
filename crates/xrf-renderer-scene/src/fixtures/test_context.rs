use std::sync::{Arc, Mutex, MutexGuard, OnceLock, PoisonError};
use std::thread;
use std::time::{Duration, Instant};

use xrf_renderer_contract::RenderBackend;
use xrf_renderer_core::PipelineCache;
use xrf_testing::GpuRequirement;

use crate::context::gpu_context::GpuContext;
use crate::fixtures::test_libraries::checkout_dxc;
use crate::fixtures::test_log::TestLog;
use crate::frame::readback::gpu_readback::GpuReadback;

/// Context every test of the process shares, or why no backend started one.
static SHARED: OnceLock<Result<GpuContext, String>> = OnceLock::new();

/// Returns the headless context every test of the process shares, on the first backend of the platform that starts, as
/// the application does, with D3D12 compiling through the checkout's DXC.
///
/// Starting a device takes several times longer than most tests, and starts wait on one another. wgpu keeps error
/// scopes per thread, so tests running at once do not see each other's errors. A test that has wgpu destroy the device
/// takes its own (`create_own_test_context`). One that has Direct3D remove it needs a process of its own, since the
/// removal takes every device of the process on that graphics card (`tests::thread::lost_gpu` of `xrf-renderer`).
///
/// Without an adapter it returns `None` after reporting that the test skipped `what`, or fails where the run requires a
/// GPU.
///
/// # Panics
///
/// Panics with the reason once the shared device is lost, as nothing can draw on it again. The test that lost it is
/// named by wgpu's error in the log (`TestLog`).
#[track_caller]
pub fn create_test_context(what: &str) -> Option<GpuContext> {
  TestLog::note_test();

  let context: Option<GpuContext> = accept(SHARED.get_or_init(start).clone(), what);

  if let Some(reason) = context.as_ref().and_then(GpuContext::describe_loss) {
    panic!("Another test lost the shared GPU device, named by wgpu's error in this run's output: {reason}");
  }

  context
}

/// Returns a context as `create_test_context` does, on a device no other test uses.
pub fn create_own_test_context(what: &str) -> Option<GpuContext> {
  TestLog::note_test();

  accept(start(), what)
}

/// Returns the pipelines of the shipped shaders on `context`'s device: one cache for every test on the shared device, a
/// new one on a test's own. Compiling the same shaders again takes far longer than most tests.
pub fn get_test_pipelines(context: &GpuContext) -> Arc<PipelineCache> {
  static PIPELINES: OnceLock<Arc<PipelineCache>> = OnceLock::new();

  let create = || Arc::new(PipelineCache::with_driver_cache(&context.device, None));

  match SHARED.get() {
    Some(Ok(shared)) if shared.device == context.device => Arc::clone(PIPELINES.get_or_init(create)),
    _ => create(),
  }
}

/// Waits for a test's turn to build every pass over the tests' pipelines, held until the returned guard is dropped.
///
/// Built side by side, each would compile the pipelines the first one leaves for the rest.
pub fn lock_pass_build() -> MutexGuard<'static, ()> {
  static BUILDING: Mutex<()> = Mutex::new(());

  BUILDING.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Waits until the GPU is done and every `GpuReadback` this thread requested is back.
///
/// A wait for the GPU alone is not enough on the shared device: any thread's poll or submit may take this thread's
/// callbacks, and run them only after the wait returns.
#[track_caller]
pub fn wait_for_readbacks(context: &GpuContext) {
  const LIMIT: Duration = Duration::from_secs(10);

  let started: Instant = Instant::now();

  loop {
    context
      .device
      .poll(wgpu::PollType::wait_indefinitely())
      .expect("the GPU to finish");

    if !GpuReadback::is_any_pending() {
      return;
    }

    assert!(started.elapsed() < LIMIT, "a copy is not back after {LIMIT:?}");
    thread::yield_now();
  }
}

/// Starts a context, or returns every backend's reason when none starts.
fn start() -> Result<GpuContext, String> {
  TestLog::install();

  let mut findings: Vec<String> = Vec::new();

  for backend in RenderBackend::ALL.iter().copied() {
    match GpuContext::create_headless(backend, checkout_dxc().as_deref()) {
      Ok(context) => return Ok(context),
      Err(error) => findings.push(format!("{}: {error}", backend.get_label())),
    }
  }

  Err(findings.join("; "))
}

fn accept(started: Result<GpuContext, String>, what: &str) -> Option<GpuContext> {
  started
    .inspect_err(|findings| GpuRequirement::skip_without_device(format_args!("no GPU {what} ({findings})")))
    .ok()
}
