use xrf_renderer_contract::RenderBackend;
use xrf_testing::GpuRequirement;

use crate::context::gpu_context::GpuContext;
use crate::tests::support::test_libraries::checkout_dxc;

/// Creates a headless context on the first backend of the platform that starts, as the application does, with D3D12
/// compiling through the checkout's DXC.
///
/// Without an adapter it returns `None` after reporting that the test skipped `what`, or fails where the run requires a
/// GPU.
pub(crate) fn create_test_context(what: &str) -> Option<GpuContext> {
  let mut findings: Vec<String> = Vec::new();

  for backend in RenderBackend::ALL.iter().copied() {
    match GpuContext::create_headless(backend, checkout_dxc().as_deref()) {
      Ok(context) => return Some(context),
      Err(error) => findings.push(format!("{}: {error}", backend.get_label())),
    }
  }

  GpuRequirement::skip_without_device(format_args!("no GPU {what} ({})", findings.join("; ")));

  None
}
