use std::time::Duration;

use xrf_audio_scene::AudioSceneEmitter;

use crate::sound::level::sound_clock::SoundClock;

/// The one time a level's sound is kept in, its schedules' waits and every emitter's start and end alike: the level's
/// clock added up a frame at a time, which goes on from where it stands when a sequence hands that clock back.
///
/// It takes each step whole, unlike `EngineClock`, whose longest is clamped: the audio plays on through a long frame,
/// so a sound timed by clamped steps would be held to play after it had ended. The audio, which hears a clock of its
/// own, is told when a sound starts and stops by how long ago or ahead that is ([`Self::place`]).
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct SoundTime {
  now: Duration,
  /// The last step taken.
  step: Duration,
  /// The level's clock at the last step.
  level: Duration,
  /// The audio's clock now.
  audio: Duration,
}

impl SoundTime {
  /// Steps to the frame at `clock` by the time the level's clock passed, none where it went back.
  pub(crate) fn advance(&mut self, clock: SoundClock) {
    self.step_by(clock.level.saturating_sub(self.level), clock);
  }

  /// Stands at the frame at `clock`, the first after a sequence, whichever way the level's clock jumped to it.
  pub(crate) fn resume(&mut self, clock: SoundClock) {
    self.step_by(Duration::ZERO, clock);
  }

  pub(crate) fn get_now(&self) -> Duration {
    self.now
  }

  /// The last step taken, none on the first frame after a sequence.
  pub(crate) fn get_step(&self) -> Duration {
    self.step
  }

  pub(crate) fn get_audio(&self) -> Duration {
    self.audio
  }

  /// Puts an emitter's start and stop on the audio's clock. One that started before that clock's nought, as a sequence
  /// longer than the level has played leaves them, starts there as far into its sound as it has played.
  pub(crate) fn place(&self, emitter: &mut AudioSceneEmitter) {
    let early: Duration = self.now.saturating_sub(self.audio + emitter.start);

    emitter.offset = emitter.offset.saturating_add(
      Duration::try_from_secs_f64(early.as_secs_f64() * f64::from(emitter.frequency)).unwrap_or(Duration::MAX),
    );
    emitter.start = self.get_audio_time(emitter.start);
    emitter.stop = emitter.stop.map(|stop| self.get_audio_time(stop));
  }

  /// When `at` falls on the audio's clock, its nought where that is earlier.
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
