use std::time::Duration;

use xrf_audio_scene::AudioSceneEmitter;

use crate::sound::level::sound_clock::SoundClock;

/// Time of a level's sound, used by every schedule and emitter: the level's clock accumulated frame by frame,
/// continuing after a sequence.
///
/// Steps are not clamped as in `EngineClock`: the audio plays on through a long frame, so clamped steps would play a
/// sound after its end. Emitter times are converted to the audio's clock by [`Self::place`].
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct SoundTime {
  now: Duration,
  /// Length of the last step.
  step: Duration,
  /// Level's clock at the last step.
  level: Duration,
  /// Audio's clock at the last step.
  audio: Duration,
}

impl SoundTime {
  /// Steps to the frame at `clock`; no time passes when the level's clock went back.
  pub(crate) fn advance(&mut self, clock: SoundClock) {
    self.step_by(clock.level.saturating_sub(self.level), clock);
  }

  /// Continues at the frame at `clock`, the first after a sequence, wherever the level's clock jumped.
  pub(crate) fn resume(&mut self, clock: SoundClock) {
    self.step_by(Duration::ZERO, clock);
  }

  pub(crate) fn get_now(&self) -> Duration {
    self.now
  }

  /// Returns the length of the last step, zero on the first frame after a sequence.
  pub(crate) fn get_step(&self) -> Duration {
    self.step
  }

  pub(crate) fn get_audio(&self) -> Duration {
    self.audio
  }

  /// Converts an emitter's start and stop to the audio's clock.
  ///
  /// An emitter that would start before zero on that clock, as after a sequence longer than the level has played,
  /// starts at zero, that much further into its sound.
  pub(crate) fn place(&self, emitter: &mut AudioSceneEmitter) {
    let early: Duration = self.now.saturating_sub(self.audio + emitter.start);

    emitter.offset = emitter.offset.saturating_add(
      Duration::try_from_secs_f64(early.as_secs_f64() * f64::from(emitter.frequency)).unwrap_or(Duration::MAX),
    );
    emitter.start = self.get_audio_time(emitter.start);
    emitter.stop = emitter.stop.map(|stop| self.get_audio_time(stop));
  }

  /// Returns `at` on the audio's clock, or zero when it falls before it.
  fn get_audio_time(&self, at: Duration) -> Duration {
    (self.audio + at).saturating_sub(self.now)
  }

  fn step_by(&mut self, step: Duration, clock: SoundClock) {
    self.now += step;
    self.step = step;
    self.level = clock.level;
    self.audio = clock.get_audio();
  }
}
