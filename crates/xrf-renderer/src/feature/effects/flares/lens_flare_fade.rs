use std::time::Instant;

use xrf_math::EPS_S;

/// State of the fade between two lens flares, `CLensFlare::LFState`.
#[derive(Clone, Copy, Debug, PartialEq)]
enum FadeStep {
  /// Fading in.
  Show,
  /// Fully shown.
  Idle,
  /// Fading out before the next one fades in.
  Hide,
}

/// Lens flare a viewport draws. When the keyframes name another, it fades out over its own `blend_down_time` and the
/// next one in over its `blend_rise_time`, in game seconds, as in `CLensFlare::OnFrame`.
#[derive(Debug)]
pub(crate) struct LensFlareFade {
  current: Option<String>,
  step: Option<FadeStep>,
  /// `m_StateBlend`.
  blend: f32,
  last: Option<Instant>,
}

impl LensFlareFade {
  pub(crate) fn new() -> Self {
    Self {
      current: None,
      step: None,
      blend: 0.0,
      last: None,
    }
  }

  /// Steps the fade towards the lens flare `named` now by the game seconds since the last step, real seconds times
  /// `rate`. At a rate of 0, a paused clock, every fade step completes at once. `times` returns a lens flare's rise and
  /// down times.
  pub(crate) fn advance(
    &mut self,
    named: Option<&str>,
    times: impl Fn(&str) -> Option<(f32, f32)>,
    now: Instant,
    rate: f32,
  ) {
    let delta: f32 = self
      .last
      .map_or(0.0, |last| now.saturating_duration_since(last).as_secs_f32());
    let game: f32 = if rate > 0.0 { delta * rate } else { f32::INFINITY };
    let speed = |seconds: f32| 1.0 / (seconds.max(0.0) + EPS_S);
    let rise = |name: Option<&String>| {
      name
        .and_then(|it| times(it))
        .map_or(1.0 / EPS_S, |(rise, _)| speed(rise))
    };
    let down = |name: Option<&String>| {
      name
        .and_then(|it| times(it))
        .map_or(1.0 / EPS_S, |(_, down)| speed(down))
    };

    self.last = Some(now);

    match self.step {
      None => {
        self.step = Some(FadeStep::Show);
        self.current = named.map(str::to_owned);
      }
      Some(FadeStep::Idle) => {
        if named != self.current.as_deref() {
          self.step = Some(FadeStep::Hide);
        }
      }
      Some(FadeStep::Show) => {
        self.blend += rise(self.current.as_ref()) * game;

        if self.blend >= 1.0 {
          self.step = Some(FadeStep::Idle);
        }
      }
      Some(FadeStep::Hide) => {
        self.blend -= down(self.current.as_ref()) * game;

        if self.blend <= 0.0 {
          self.step = Some(FadeStep::Show);
          self.current = named.map(str::to_owned);
          self.blend = 0.0;
        }
      }
    }

    self.blend = self.blend.clamp(0.0, 1.0);
  }

  /// Forgets the lens flare drawn, so the next step shows the one named then in full, without a fade.
  pub(crate) fn settle(&mut self) {
    self.current = None;
    self.step = None;
    self.blend = 1.0;
    self.last = None;
  }

  /// Returns the name of the lens flare drawn now, if any.
  pub(crate) fn get_shown(&self) -> Option<&str> {
    self.current.as_deref()
  }

  /// Returns how far the lens flare drawn now has faded in.
  pub(crate) fn get_blend(&self) -> f32 {
    self.blend
  }
}
