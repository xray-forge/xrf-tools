use std::sync::mpsc::{Receiver, RecvTimeoutError};
use std::time::Duration;

use xrf_editor_core::TauriResult;
use xrf_renderer_contract::RenderViewportId;

/// Waits for the render thread's answers on a blocking thread outside the application's pool.
pub struct RenderAnswer;

impl RenderAnswer {
  /// Longest wait for a viewport's answer; a minimised or hidden viewport draws no frame.
  pub const TIMEOUT: Duration = Duration::from_secs(2);

  /// Waits up to `timeout` for the render thread's answer; `missing` is the error message when none comes.
  ///
  /// # Errors
  ///
  /// Returns `missing` on a timeout, and `missing` with a note when the reply was dropped because the viewport is not
  /// drawn or the render thread stopped.
  pub async fn await_answer<T: Send + 'static>(
    answer: Receiver<T>,
    timeout: Duration,
    missing: String,
  ) -> TauriResult<T> {
    tauri::async_runtime::spawn_blocking(move || answer.recv_timeout(timeout))
      .await
      .map_err(|error| format!("{missing}: {error}"))?
      .map_err(|error| match error {
        RecvTimeoutError::Timeout => missing,
        RecvTimeoutError::Disconnected => format!("{missing}: the renderer does not draw it"),
      })
  }

  /// Waits up to `TIMEOUT` for a viewport's answer; `what` names the answer in errors.
  ///
  /// # Errors
  ///
  /// Returns an error naming the viewport and `what` when no answer comes in time or the reply is dropped.
  pub(super) async fn await_viewport<T: Send + 'static>(
    answer: Receiver<T>,
    viewport: RenderViewportId,
    what: &str,
  ) -> TauriResult<T> {
    Self::await_answer(answer, Self::TIMEOUT, format!("Viewport {viewport} answered no {what}")).await
  }
}
