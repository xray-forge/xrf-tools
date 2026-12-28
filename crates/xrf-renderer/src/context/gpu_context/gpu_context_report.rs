use xrf_dlss::Dlss;
use xrf_renderer_contract::{RenderDeviceReport, RenderDlssAvailability};

use crate::context::gpu_context::GpuContext;
use crate::context::gpu_requirements::can_trace;

impl GpuContext {
  /// Returns the report of the device and its capabilities; DLSS counts as absent while it is still starting.
  pub(crate) fn report(&self, dlss: Option<&Dlss>) -> RenderDeviceReport {
    let (dlss, ray_reconstruction): (RenderDlssAvailability, RenderDlssAvailability) = Self::get_dlss(dlss);

    RenderDeviceReport {
      backend: self.backend,
      adapter: self.adapter_name.clone(),
      driver: self.driver.clone(),
      has_ray_queries: can_trace(&self.device),
      dlss,
      ray_reconstruction,
    }
  }

  /// Returns whether `report` still matches the device and `dlss`, without building a new report.
  pub(crate) fn is_reported_by(&self, report: &RenderDeviceReport, dlss: Option<&Dlss>) -> bool {
    report.backend == self.backend
      && report.adapter == self.adapter_name
      && report.has_ray_queries == can_trace(&self.device)
      && (report.dlss, report.ray_reconstruction) == Self::get_dlss(dlss)
  }

  /// Returns the availability of DLSS upscaling and of ray reconstruction.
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
