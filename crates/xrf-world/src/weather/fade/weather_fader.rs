use std::time::{Duration, Instant};

use xrf_renderer_contract::RenderLighting;

use crate::weather::fade::fade_skies::FadeSkies;
use crate::weather::fade::weather_fade::WeatherFade;

/// Longest real time a fade waits for its skies before it starts without them.
const LONGEST_WAIT: Duration = Duration::from_secs(2);

/// Fade in progress, from the last lighting shown to the current weather.
struct Fading {
  from: RenderLighting,
  /// Time a frame first asked for the fade, if one has.
  asked_at: Option<Instant>,
  /// Start time; `None` while its skies are being loaded.
  started_at: Option<Instant>,
  duration: Duration,
}

/// Fade from the last lighting shown to the current weather.
///
/// It waits at most two seconds for the new skies, then runs its duration. A cut is a fade of zero duration: the old
/// lighting is held until the skies are ready, then the new one is shown whole.
#[derive(Default)]
pub(crate) struct WeatherFader {
  fading: Option<Fading>,
}

impl WeatherFader {
  pub(crate) fn is_fading(&self) -> bool {
    self.fading.is_some()
  }

  /// Returns whether a cut is waiting for its skies.
  pub(crate) fn is_cutting(&self) -> bool {
    self.fading.as_ref().is_some_and(|fading| fading.duration.is_zero())
  }

  /// Starts a fade in place of the current one; its wait begins with the first frame that asks for it.
  pub(crate) fn start(&mut self, from: RenderLighting, duration: Duration) {
    self.fading = Some(Fading {
      from,
      asked_at: None,
      started_at: None,
      duration,
    });
  }

  pub(crate) fn stop(&mut self) {
    self.fading = None;
  }

  /// Records that a frame asked for the fade, which starts the wait for its skies the first time.
  pub(crate) fn ask(&mut self, now: Instant) {
    if let Some(fading) = &mut self.fading {
      fading.asked_at.get_or_insert(now);
    }
  }

  /// Returns the lighting to draw: the fade in progress, or `target` without one; a fade starts once its `skies` are
  /// ready.
  pub(crate) fn apply(&mut self, now: Instant, target: &RenderLighting, skies: FadeSkies) -> RenderLighting {
    let Some(fading) = &mut self.fading else {
      return target.clone();
    };

    if fading.started_at.is_none()
      && (skies == FadeSkies::Up || now.duration_since(fading.asked_at.unwrap_or(now)) >= LONGEST_WAIT)
    {
      fading.started_at = Some(now);
    }

    let progress: f32 = match fading.started_at {
      // A waiting cut keeps the old time of day too, unlike a fade, which takes the new weather's.
      None if fading.duration.is_zero() => return fading.from.clone(),
      None => 0.0,
      Some(_) if fading.duration.is_zero() => 1.0,
      Some(started) => now.duration_since(started).as_secs_f32() / fading.duration.as_secs_f32(),
    };
    let lighting: RenderLighting = WeatherFade::blend(&fading.from, target, progress);

    if progress >= 1.0 {
      self.fading = None;
    }

    lighting
  }
}
