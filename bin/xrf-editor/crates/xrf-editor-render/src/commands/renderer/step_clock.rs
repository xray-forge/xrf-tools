use std::time::Duration;

use tauri::State;
use xrf_editor_core::TauriResult;

use crate::renderer::Renderer;

/// Longest accepted clock step; a longer one only runs the scene clocks towards the platform clock's limit.
const LONGEST_STEP: Duration = Duration::from_secs(3600);

/// Advances every scene's clock by `seconds` per frame from the next frame on, regardless of the real frame time.
///
/// Null returns to real time.
#[cfg_attr(feature = "typescript-bindings", specta::specta)]
#[tauri::command(rename = "step_clock")]
pub(crate) fn render_step_clock(renderer: State<'_, Renderer>, seconds: Option<f32>) -> TauriResult {
  let step: Option<Duration> = seconds
    .map(|seconds| {
      Duration::try_from_secs_f32(seconds)
        .ok()
        .filter(|step| !step.is_zero() && *step <= LONGEST_STEP)
        .ok_or_else(|| {
          format!(
            "A clock steps by a positive time of at most {} s, not {seconds} s",
            LONGEST_STEP.as_secs()
          )
        })
    })
    .transpose()?;

  renderer.step_clock(step);

  Ok(())
}
