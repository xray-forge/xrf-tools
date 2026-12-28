use std::time::Duration;

use crate::frame::timing::presented_frame::PresentedFrame;

/// Time between two presents, split by what the render thread did. All in milliseconds.
#[derive(Clone, Copy, Debug)]
pub(crate) struct FrameParts {
  pub interval: f32,
  pub image_wait: f32,
  pub cpu: f32,
}

impl FrameParts {
  /// Splits the `interval` that ended with the present of `frame`.
  pub(crate) fn of(interval: Duration, frame: &PresentedFrame<'_>) -> Self {
    let to_milliseconds = |time: Duration| time.as_secs_f32() * 1000.0;

    Self {
      interval: to_milliseconds(interval),
      image_wait: to_milliseconds(frame.phases.acquire),
      cpu: to_milliseconds(frame.phases.update + frame.cpu),
    }
  }

  /// Returns the time neither spent on work nor on waiting for an image.
  pub(crate) fn get_other(&self) -> f32 {
    (self.interval - self.image_wait - self.cpu).max(0.0)
  }
}
