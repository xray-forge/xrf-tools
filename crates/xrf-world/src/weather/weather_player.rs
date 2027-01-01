use std::time::{Duration, Instant};

use xrf_environment::{
  WeatherEffectStart, WeatherEffectTimeline, WeatherMix, WeatherMixPoint, WeatherMixer, WeatherPair,
  WeatherPlayedKeyframe, WeatherTime,
};
use xrf_math::glam::Vec3;
use xrf_renderer_contract::RenderLighting;

use crate::contract::weather::world_weather_control::WorldWeatherControl;
use crate::contract::weather::world_weather_effect_report::WorldWeatherEffectReport;
use crate::contract::weather::world_weather_report::WorldWeatherReport;
use crate::contract::weather::world_weather_transition::WorldWeatherTransition;
use crate::host::weather::world_thunderbolts::WorldThunderbolts;
use crate::host::world_host_clock::WorldHostClock;
use crate::weather::fade::fade_skies::FadeSkies;
use crate::weather::fade::weather_fader::WeatherFader;
use crate::weather::played_weather::PlayedWeather;
use crate::weather::playing_effect::PlayingEffect;
use crate::weather::thunder::strike_thunder::StrikeThunder;
use crate::weather::thunder::thunder_play::ThunderPlay;
use crate::weather::thunder::weather_thunder::WeatherThunder;
use crate::weather::weather_ambients::WeatherAmbients;
use crate::weather::weather_lighting::WeatherLighting;

/// Seconds from midnight to noon.
const NOON: f32 = 12.0 * 60.0 * 60.0;

/// Seconds in a day.
const DAY: f32 = 24.0 * 60.0 * 60.0;

/// Longest real step of the clock, so a view shown again after a while does not skip hours.
const LONGEST_STEP: Duration = Duration::from_secs(1);

/// Longest step of the host clock in one frame, in game seconds; a longer one is a seek, as after sleeping.
const LONGEST_FOLLOW: f32 = 60.0 * 60.0;

/// Distance the view moves before the modifiers are weighed again, in metres.
const VIEW_STEP: f32 = 0.5;

/// Weather playback of a viewport: its clock, the engine's pair of keyframes, the effect over them, the mix at the
/// view, and the fade after a change of weather.
pub(crate) struct WeatherPlayer {
  weather: Option<PlayedWeather>,
  control: WorldWeatherControl,
  /// Host clock followed this frame, if any, instead of the own clock.
  followed: Option<WorldHostClock>,
  /// Last rate at which the host ran its day, kept while the host holds the day; `None` while it runs none.
  followed_rate: Option<f32>,
  /// Time of day, in seconds since midnight.
  time: f32,
  effect: Option<PlayingEffect>,
  /// View position at which the modifiers were last weighed, in engine space.
  view: [f32; 3],
  mix: Option<WeatherMix>,
  /// Lighting last drawn, from which a fade starts.
  shown: Option<RenderLighting>,
  /// Ambients of the last mix.
  ambients: WeatherAmbients,
  pair: WeatherPair,
  fader: WeatherFader,
  advanced_at: Option<Instant>,
  is_changed: bool,
  /// Whether the keyframe pair was set without the clock walking to it, as when an effect starts or ends.
  is_jumped: bool,
  thunder: WeatherThunder,
  /// Whether a strike lit the last frame, so the frame after it must restore the lighting.
  is_flashing: bool,
  /// Origin of the thunder's clock, the time of the first frame.
  epoch: Option<Instant>,
  /// Number of times the lighting was cut instead of blended.
  cuts: u64,
}

impl Default for WeatherPlayer {
  fn default() -> Self {
    Self {
      weather: None,
      control: WorldWeatherControl::default(),
      followed: None,
      followed_rate: None,
      time: NOON,
      effect: None,
      view: [0.0; 3],
      mix: None,
      shown: None,
      ambients: WeatherAmbients::default(),
      pair: WeatherPair::default(),
      fader: WeatherFader::default(),
      advanced_at: None,
      is_changed: false,
      is_jumped: false,
      thunder: WeatherThunder::new(Self::THUNDER_SEED),
      is_flashing: false,
      epoch: None,
      cuts: 0,
    }
  }
}

impl WeatherPlayer {
  /// Seed of the strikes on every play, so a driven capture repeats the same bolts at the same moments.
  const THUNDER_SEED: u64 = 0x7B0_17ED;

  /// Returns whether a weather plays in place of the default lighting.
  pub(crate) fn is_playing(&self) -> bool {
    self.weather.is_some()
  }

  /// Returns the next keyframe the clock walks to, whose skies are fetched ahead.
  pub(crate) fn get_next(&self) -> Option<&WeatherPlayedKeyframe> {
    let [_, to] = self.pair.get()?;

    WeatherPair::select_next(self.get_keyframes()?, to.time + 0.5)
  }

  /// Plays a weather from now on, or nothing, with the given transition from the lighting shown.
  pub(crate) fn take(&mut self, weather: Option<PlayedWeather>, transition: WorldWeatherTransition) {
    match &self.shown {
      Some(shown) if weather.is_some() => self.fader.start(shown.clone(), transition.get_duration()),
      _ => self.fader.stop(),
    }

    self.weather = weather;
    self.effect = None;
    self.mix = None;
    self.pair.reset();
    self.thunder.reset();
    self.is_changed = true;

    if self.weather.is_none() {
      self.cuts += u64::from(self.shown.take().is_some());
      self.ambients = WeatherAmbients::default();
    }
  }

  /// Returns the ambients of the current keyframes, empty while nothing plays.
  pub(crate) fn get_ambients(&self) -> &WeatherAmbients {
    &self.ambients
  }

  /// Returns the last weather mix; `None` while nothing plays.
  pub(crate) fn get_mix(&self) -> Option<&WeatherMix> {
    self.weather.as_ref().and(self.mix.as_ref())
  }

  /// Returns the number of times the lighting was cut instead of blended.
  pub(crate) fn get_cuts(&self) -> u64 {
    self.cuts
  }

  /// Returns the time of day, in seconds since midnight.
  pub(crate) fn get_time(&self) -> f32 {
    self.time
  }

  /// Takes the strikes that thundered since the last call.
  pub(crate) fn take_thunders(&mut self) -> std::vec::Drain<'_, StrikeThunder> {
    self.thunder.take_thunders()
  }

  pub(crate) fn set_control(&mut self, control: WorldWeatherControl) {
    self.control = control;
    self.is_changed = true;
  }

  /// Returns game seconds per real second: the host's rate while it runs the day, else the factor; zero while paused.
  pub(crate) fn get_clock_rate(&self) -> f32 {
    if let Some(clock) = self.followed {
      clock.rate
    } else if self.control.is_paused {
      0.0
    } else {
      self.control.factor
    }
  }

  /// Follows the host clock, or the own clock for `None`.
  ///
  /// Forward steps advance the clock and effects; backward steps, and steps longer than [`LONGEST_FOLLOW`], seek.
  pub(crate) fn follow_clock(&mut self, clock: Option<WorldHostClock>) {
    self.followed = clock;

    let Some(clock) = clock else {
      self.followed_rate = None;

      return;
    };

    if clock.rate > 0.0 {
      self.followed_rate = Some(clock.rate);
    }

    let ahead: f32 = (clock.time - self.time).rem_euclid(DAY);

    if ahead == 0.0 {
      return;
    }

    if ahead <= LONGEST_FOLLOW {
      self.run(ahead);
      // Rounding across midnight could leave the time ahead of the host's clock, whose next reading would then be a
      // step back.
      self.time = WeatherTime::of_day(clock.time);
    } else {
      self.seek(clock.time);
    }
  }

  /// Jumps to a time of day and ends the current effect.
  ///
  /// The old lighting stays until the skies of the new time are loaded, and is then cut.
  pub(crate) fn seek(&mut self, time: f32) {
    self.time = WeatherTime::of_day(time);
    self.effect = None;
    self.pair.reset();
    self.is_changed = true;

    // A cut already waiting goes on, so dragging the clock does not restart the wait.
    if let Some(shown) = &self.shown
      && !self.fader.is_cutting()
    {
      self.fader.start(shown.clone(), Duration::ZERO);
    }
  }

  /// Plays a weather effect (`SetWeatherFX`), or stops it for `None` (`StopWFX`); one already playing first returns to
  /// the cycle.
  pub(crate) fn play_effect(&mut self, name: Option<&str>) {
    self.stop_effect();

    let (Some(name), Some(weather)) = (name, &self.weather) else {
      return;
    };
    let Some(effect) = weather.get_effect(name) else {
      log::warn!("There is no weather effect '{name}' to play");

      return;
    };

    self.pair.advance(&weather.keyframes, self.time);

    let Some(current) = self.pair.get() else {
      return;
    };
    let Some(timeline) = WeatherEffectTimeline::new(WeatherEffectStart {
      name,
      effect: &effect,
      cycle: &weather.keyframes,
      current,
      time: self.time,
      factor: self.followed_rate.unwrap_or(self.control.factor),
    }) else {
      return;
    };

    self.pair.set(timeline.start.clone());
    self.effect = Some(PlayingEffect {
      remaining: timeline.duration,
      timeline,
    });
    self.is_changed = true;
    self.is_jumped = true;
  }

  /// Advances the clock by a frame, mixes the weather again when anything changed, and adds the strikes `thunder`
  /// allows.
  ///
  /// Returns the new lighting, or `None` when it did not change or nothing plays. `is_up` tells whether a lighting's
  /// skies are loaded, which a fade waits for.
  pub(crate) fn advance(
    &mut self,
    now: Instant,
    view: [f32; 3],
    thunder: ThunderPlay,
    is_up: impl FnMut(&RenderLighting) -> bool,
  ) -> Option<RenderLighting> {
    let step: Duration = self
      .advanced_at
      .map_or(Duration::ZERO, |at| now.saturating_duration_since(at).min(LONGEST_STEP));

    self.advanced_at = Some(now);

    let weather: &PlayedWeather = self.weather.as_ref()?;
    let control: WorldWeatherControl = self.control;
    let has_modifiers: bool = !weather.level.modifiers.is_empty();

    if self.followed.is_none() && !control.is_paused && control.factor > 0.0 && !step.is_zero() {
      self.run(step.as_secs_f32() * control.factor);
    }

    if has_modifiers && Vec3::from(view).distance(Vec3::from(self.view)) > VIEW_STEP {
      self.view = view;
      self.is_changed = true;
    }

    if self.fader.is_fading() {
      self.fader.ask(now);
      self.is_changed = true;
    }

    let lighting: Option<RenderLighting> = if self.is_changed {
      self.relight(now, is_up)
    } else {
      None
    };

    self.flash(now, view, thunder, lighting)
  }

  /// Returns the lighting under the current strike, the plain lighting in the frame after one ends, or `lighting`
  /// unchanged.
  fn flash(
    &mut self,
    now: Instant,
    view: [f32; 3],
    play: ThunderPlay,
    lighting: Option<RenderLighting>,
  ) -> Option<RenderLighting> {
    let clock: Duration = now.saturating_duration_since(*self.epoch.get_or_insert(now));
    let (Some(weather), Some(mix), Some(shown)) = (&self.weather, &self.mix, &self.shown) else {
      return lighting;
    };
    let thunderbolts: &WorldThunderbolts = &weather.level.thunderbolts;
    let flash = self.thunder.advance(thunderbolts, mix, play, clock, Vec3::from(view));

    if let (Some(flash), Some(settings)) = (flash, thunderbolts.settings) {
      self.is_flashing = true;

      return Some(flash.light(lighting.as_ref().unwrap_or(shown), &settings));
    }

    if self.is_flashing {
      self.is_flashing = false;

      return lighting.or_else(|| Some(shown.clone()));
    }

    lighting
  }

  /// Reports the weather's state; `None` while nothing plays.
  pub(crate) fn report(&self) -> Option<WorldWeatherReport> {
    let (mix, pair, weather) = (self.mix.as_ref()?, self.pair.get()?, self.weather.as_ref()?);
    let current: WeatherMix = WeatherMixer {
      engine: weather.get_engine(),
      sun: weather.get_sun(&self.control),
      modifiers: &[],
    }
    .mix_pair([pair[0].as_mixed(), pair[1].as_mixed()], self.get_point());
    let heavier: &WeatherPlayedKeyframe = &pair[usize::from(current.weight >= 0.5)];

    Some(WorldWeatherReport {
      time: self.time,
      between: mix.between,
      weight: mix.weight,
      effect: self.effect.as_ref().map(|effect| WorldWeatherEffectReport {
        name: effect.timeline.name.clone(),
        remaining: effect.remaining,
      }),
      modifiers: mix.modifiers,
      current: Box::new(current.to_descriptor(&heavier.descriptor)),
      ambient: None,
    })
  }

  /// Returns the keyframes playing now: the effect's while one plays, else the weather's.
  fn get_keyframes(&self) -> Option<&[WeatherPlayedKeyframe]> {
    match &self.effect {
      Some(effect) => Some(&effect.timeline.keyframes),
      None => self.weather.as_ref().map(|weather| weather.keyframes.as_slice()),
    }
  }

  fn get_point(&self) -> WeatherMixPoint {
    WeatherMixPoint {
      time: self.time,
      view: self.view,
    }
  }

  /// Mixes the weather again and applies the fade from the lighting shown.
  fn relight(&mut self, now: Instant, mut is_up: impl FnMut(&RenderLighting) -> bool) -> Option<RenderLighting> {
    self.is_changed = false;

    let point: WeatherMixPoint = self.get_point();
    let weather: &PlayedWeather = self.weather.as_ref()?;
    let keyframes: &[WeatherPlayedKeyframe] = match &self.effect {
      Some(effect) => &effect.timeline.keyframes,
      None => &weather.keyframes,
    };

    self.pair.advance(keyframes, self.time);

    let pair: &[WeatherPlayedKeyframe; 2] = self.pair.get()?;
    let mix: WeatherMix = WeatherMixer {
      engine: weather.get_engine(),
      sun: weather.get_sun(&self.control),
      modifiers: &weather.level.modifiers,
    }
    .mix_pair([pair[0].as_mixed(), pair[1].as_mixed()], point);
    let target: RenderLighting = WeatherLighting::of(&mix, pair, weather.get_engine());

    self.ambients = WeatherAmbients::of(pair, mix.weight);

    // Blended instead of cut, since the skies of the engine's own blend never jump.
    if self.is_jumped
      && !self.fader.is_fading()
      && let Some(shown) = &self.shown
    {
      self
        .fader
        .start(shown.clone(), WorldWeatherTransition::Fade.get_duration());
      self.fader.ask(now);
    }

    self.is_jumped = false;

    let is_cutting: bool = self.shown.is_none() || self.fader.is_cutting();
    let lighting: RenderLighting = self.fader.apply(now, &target, FadeSkies::of(is_up(&target)));

    self.cuts += u64::from(is_cutting && !self.fader.is_fading());

    self.mix = Some(mix);
    self.shown = Some(lighting.clone());

    Some(lighting)
  }

  /// Advances the clock and the current effect, which returns to the cycle once it runs out.
  fn run(&mut self, seconds: f32) {
    self.time = WeatherTime::of_day(self.time + seconds);
    self.is_changed = true;

    if let Some(effect) = &mut self.effect {
      effect.remaining -= seconds;

      if effect.remaining <= 0.0 {
        self.stop_effect();
      }
    }
  }

  /// Ends the effect (`StopWFX`): the cycle continues from its end time, blending the keyframe there with the next.
  fn stop_effect(&mut self) {
    if let Some(effect) = self.effect.take() {
      self.pair.set(effect.timeline.end);
      self.is_changed = true;
      self.is_jumped = true;
    }
  }
}
