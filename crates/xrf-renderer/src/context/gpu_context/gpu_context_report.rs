use xrf_dlss::Dlss;

use crate::context::gpu_context::GpuContext;
use crate::context::gpu_requirements::can_trace;
use crate::contract::report::device::render_device_report::RenderDeviceReport;
use crate::contract::settings::gpu::render_dlss_availability::RenderDlssAvailability;

impl GpuContext {
  /// What it is and can do, with `dlss` as started; DLSS is reported absent while it is still starting.
  pub(crate) fn report(&self, dlss: Option<&Dlss>) -> RenderDeviceReport {
    let (dlss, ray_reconstruction): (RenderDlssAvailability, RenderDlssAvailability) = Self::get_dlss(dlss);

    RenderDeviceReport {
      backend: self.backend,
      adapter: self.adapter_name.clone(),
      has_ray_queries: can_trace(&self.device),
      dlss,
      ray_reconstruction,
    }
  }

  /// Whether `report` is the one it would make now with `dlss`, compared without making one.
  pub(crate) fn is_reported_by(&self, report: &RenderDeviceReport, dlss: Option<&Dlss>) -> bool {
    report.backend == self.backend
      && report.adapter == self.adapter_name
      && report.has_ray_queries == can_trace(&self.device)
      && (report.dlss, report.ray_reconstruction) == Self::get_dlss(dlss)
  }

  /// DLSS's upscaling and ray reconstruction availability, with `dlss` as started.
  fn get_dlss(dlss: Option<&Dlss>) -> (RenderDlssAvailability, RenderDlssAvailability) {
    match (Dlss::IS_BUILT, dlss) {
      (false, _) => (RenderDlssAvailability::Unbuilt, RenderDlssAvailability::Unbuilt),
      (true, Some(dlss)) => (
        RenderDlssAvailability::Available,
        if dlss.has_ray_reconstruction() {
          RenderDlssAvailability::Available
        } else {
          RenderDlssAvailability::Unsupported
        },
      ),
      (true, None) => (RenderDlssAvailability::Unsupported, RenderDlssAvailability::Unsupported),
    }
  }
}
