use std::time::{Duration, Instant};

use xrf_renderer_contract::RenderLighting;

use crate::weather::fade::fade_skies::FadeSkies;
use crate::weather::fade::weather_fade::WeatherFade;

/// Real time a fade waits for the skies it fades into before it starts without them.
const LONGEST_WAIT: Duration = Duration::from_secs(2);

/// A fade from what was shown into what the weather shows now.
struct Fading {
  from: RenderLighting,
  /// When it was first asked for, or none until a frame has.
  asked_at: Option<Instant>,
  /// When it started, or none while the skies it fades into are still going up.
  started_at: Option<Instant>,
  duration: Duration,
}

/// A fade from what was shown into what the weather shows now: it waits for the skies it fades into to go up, two
/// seconds at most, then runs its time. A cut is a fade of no time: it waits for its skies as any other does, what was
/// shown held whole till then, and then shows the weather whole.
#[derive(Default)]
pub(crate) struct WeatherFader {
  fading: Option<Fading>,
}

impl WeatherFader {
  pub(crate) fn is_fading(&self) -> bool {
    self.fading.is_some()
  }

  /// Whether a cut waits for its skies.
  pub(crate) fn is_cutting(&self) -> bool {
    self.fading.as_ref().is_some_and(|fading| fading.duration.is_zero())
  }

  /// Starts a fade, in place of any before it, which waits from the frame that first asks for it.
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

  /// Notes a frame asking for the fade, which it waits for its skies from the first time.
  pub(crate) fn ask(&mut self, now: Instant) {
    if let Some(fading) = &mut self.fading {
      fading.asked_at.get_or_insert(now);
    }
  }

  /// What to draw: the fade under way, or the weather where none is; a fade starts once its `skies` are up.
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
      // Its hour too, which a fade takes from the weather ahead as one that changes no clock.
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
