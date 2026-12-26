use serde::{Deserialize, Serialize};
use xrf_renderer_core::RenderGpu;

/// GPU that a backend can draw on.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, Deserialize, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RenderGpuDescription {
  pub gpu: RenderGpu,
  pub name: String,
  /// Driver and its version as the API reports them, for example `NVIDIA 617.14`, or `None` when it reports neither.
  pub driver: Option<String>,
}

impl RenderGpuDescription {
  /// Returns the description of an adapter's GPU.
  pub fn describe(info: &wgpu::AdapterInfo) -> Self {
    let driver: String = [info.driver.as_str(), info.driver_info.as_str()]
      .into_iter()
      .filter(|it| !it.is_empty())
      .collect::<Vec<&str>>()
      .join(" ");

    Self {
      gpu: RenderGpu::of(info),
      name: info.name.clone(),
      driver: (!driver.is_empty()).then_some(driver),
    }
  }
}
