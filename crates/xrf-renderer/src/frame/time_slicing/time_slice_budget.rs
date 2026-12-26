use std::time::Duration;

use xrf_renderer_contract::{RENDER_TIME_SLICE_MOST, RenderFrameRate};

/// GPU time a frame gives to deferrable work.
///
/// While a scene loads it is `LOADING`. When a frame cap or vsync limits the frame rate, it is the frame interval minus
/// the smoothed GPU time and a margin, between the settings' floor and `CEILING`. Without a limit, or while the GPU
/// time is unknown, it is the floor. The budget changes only by steps of at least `HYSTERESIS`, so one slow frame does
/// not move it.
#[derive(Debug, Default)]
pub(crate) struct TimeSliceBudget {
  /// Smoothed GPU milliseconds per frame.
  gpu: Option<f32>,
  /// Display refresh interval in milliseconds, estimated from the fastest frames.
  refresh: Option<f32>,
  /// Budget granted last.
  budget: Option<f32>,
}

impl TimeSliceBudget {
  /// Maximum milliseconds per frame, which prevents bursts of deferred work.
  pub(crate) const CEILING: f32 = RENDER_TIME_SLICE_MOST;
  /// Milliseconds per frame while a scene loads (`LevelScene::is_loading`), which still presents about 15 frames a
  /// second for the loading view.
  pub(crate) const LOADING: f32 = 64.0;
  /// Smoothing time of the GPU time, in seconds.
  const SMOOTHING: f32 = 0.5;
  /// Share of the frame interval kept free, at least `MARGIN_LEAST` milliseconds.
  const MARGIN: f32 = 0.1;
  const MARGIN_LEAST: f32 = 1.0;
  /// Smallest budget change applied, in milliseconds.
  const HYSTERESIS: f32 = 0.25;
  /// Rate at which a slower interval raises the refresh estimate each frame; a faster one is taken at once.
  const REFRESH_RISE: f32 = 0.01;

  /// Updates the estimates from a frame and returns its budget in milliseconds, at least `floor`.
  ///
  /// `delta` is the time since the last frame and `span` the GPU milliseconds of the latest frame read back. While
  /// `is_loading` the estimates are left alone, so the earlier budget is still valid afterwards.
  pub(crate) fn update(
    &mut self,
    delta: Duration,
    span: Option<f32>,
    frame_rate: RenderFrameRate,
    floor: f32,
    is_loading: bool,
  ) -> f32 {
    if is_loading {
      return Self::LOADING.max(floor);
    }

    let seconds: f32 = delta.as_secs_f32();
    let interval: f32 = seconds * 1000.0;

    if let Some(span) = span {
      let share: f32 = 1.0 - (-seconds / Self::SMOOTHING).exp();

      self.gpu = Some(self.gpu.map_or(span, |gpu| gpu + (span - gpu) * share));
    }

    if interval > 0.0 {
      self.refresh = Some(self.refresh.map_or(interval, |refresh| {
        if interval < refresh {
          interval
        } else {
          refresh + (interval - refresh) * Self::REFRESH_RISE
        }
      }));
    }

    let held: Option<f32> = match frame_rate.get_interval() {
      Some(cap) => Some(cap.as_secs_f32() * 1000.0),
      None if frame_rate.is_vsync => self.refresh,
      None => None,
    };
    let wanted: f32 = match (held, self.gpu) {
      (Some(target), Some(gpu)) => {
        (target - gpu - (target * Self::MARGIN).max(Self::MARGIN_LEAST)).clamp(floor, Self::CEILING.max(floor))
      }
      _ => floor,
    };
    let budget: f32 = match self.budget {
      Some(budget) if (wanted - budget).abs() < Self::HYSTERESIS && budget >= floor => budget,
      _ => wanted,
    };

    self.budget = Some(budget);

    budget
  }
}
