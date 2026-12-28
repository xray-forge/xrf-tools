use serde::Serialize;
use xrf_renderer_contract::RenderHitchCause;

/// Number of slow frames since the start, by what held them.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GameHitchCounts {
  pub(crate) gpu_count: u32,
  pub(crate) render_thread_count: u32,
  pub(crate) swapchain_count: u32,
  pub(crate) other_count: u32,
}

impl GameHitchCounts {
  pub(crate) fn add(&mut self, cause: RenderHitchCause) {
    let count: &mut u32 = match cause {
      RenderHitchCause::Gpu => &mut self.gpu_count,
      RenderHitchCause::RenderThread => &mut self.render_thread_count,
      RenderHitchCause::Swapchain => &mut self.swapchain_count,
      RenderHitchCause::Other => &mut self.other_count,
    };

    *count += 1;
  }
}
