use std::time::{Duration, Instant};

use xrf_level_source::LevelSoundReport;
use xrf_world::WorldSceneSound;

use crate::sound::game_sound_heard::GameSoundHeard;
use crate::sound::game_sound_server::GameSoundServer;
use crate::sound::game_sound_view::GameSoundView;

/// A developer panel's read of the level's sound, on the calling thread at most once a period: the world's report,
/// copied under the world's lock, joined with the audio's description of its scene, as xrf-app joins them.
///
/// Both halves are read in place rather than kept in flight: the world's lock is held for a copy of a few dozen
/// voices, and the audio's control thread answers a description as soon as the request wakes it, finishing at most the
/// tick it is in, never waiting on the device. On Anomaly's Zaton both took under 0.2 ms at their slowest.
pub(crate) struct GameSoundRead {
  /// How long after one read the next may be made.
  period: Duration,
  /// When the last read was made, none before the first.
  read: Option<Instant>,
  heard: GameSoundHeard,
}

impl GameSoundRead {
  /// A read made at most once every `period`, none made yet.
  pub(crate) fn every(period: Duration) -> Self {
    Self {
      period,
      read: None,
      heard: GameSoundHeard::default(),
    }
  }

  /// Reads `view`'s level and how `audio` hears it at `now`, where the period passed since the last read, answering
  /// whether it read.
  pub(crate) fn read_if_due(&mut self, view: &dyn GameSoundView, audio: &dyn GameSoundServer, now: Instant) -> bool {
    if self
      .read
      .is_some_and(|read| now.saturating_duration_since(read) < self.period)
    {
      return false;
    }

    self.heard = Self::hear(view, audio);
    self.read = Some(now);

    true
  }

  /// What the last read found; nothing before the first.
  pub(crate) fn get_heard(&self) -> &GameSoundHeard {
    &self.heard
  }

  /// How long ago, at `now`, the last read was made; none before the first.
  pub(crate) fn get_age(&self, now: Instant) -> Option<Duration> {
    self.read.map(|read| now.saturating_duration_since(read))
  }

  /// What `view`'s level plays as the world schedules it, joined with how `audio` hears its scene.
  fn hear(view: &dyn GameSoundView, audio: &dyn GameSoundServer) -> GameSoundHeard {
    let Some(WorldSceneSound { scene, report }) = view.report_sound() else {
      return GameSoundHeard::default();
    };

    match audio.describe_scene(scene.0) {
      Ok(Some(heard)) => GameSoundHeard {
        gains: Some(heard.gains),
        report: Some(LevelSoundReport::join(report, heard)),
        unheard: None,
      },
      Ok(None) => GameSoundHeard {
        report: Some(report),
        gains: None,
        unheard: Some(format!("The audio has not taken scene {} yet", scene.0)),
      },
      Err(error) => GameSoundHeard {
        report: Some(report),
        gains: None,
        unheard: Some(format!("The audio did not answer: {error}")),
      },
    }
  }
}
