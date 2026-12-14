use std::time::{Duration, Instant};

use xrf_level_presentation::LevelSoundReport;
use xrf_world::WorldSceneSound;

use crate::sound::game_sound_heard::GameSoundHeard;
use crate::sound::game_sound_server::GameSoundServer;
use crate::sound::game_sound_view::GameSoundView;

/// Developer panel read of level sound on the calling thread, at most once per period: the world report copied under
/// the world lock, joined with the audio scene description as xrf-editor joins them.
///
/// Both halves are read in place: the world lock covers a copy of a few dozen voices, and the audio control thread
/// answers on wake within its current tick, never waiting on the device. On Anomaly Zaton both took under 0.2 ms at
/// worst.
pub(crate) struct GameSoundRead {
  /// Minimum time between two reads.
  period: Duration,
  /// Instant of the last read; `None` before the first.
  read: Option<Instant>,
  heard: GameSoundHeard,
}

impl GameSoundRead {
  /// Creates a read made at most once every `period`.
  pub(crate) fn every(period: Duration) -> Self {
    Self {
      period,
      read: None,
      heard: GameSoundHeard::default(),
    }
  }

  /// Reads the `view` level and how `audio` hears it at `now` when the period has passed; returns whether it read.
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

  /// Returns the last read result; empty before the first.
  pub(crate) fn get_heard(&self) -> &GameSoundHeard {
    &self.heard
  }

  /// Returns the age of the last read at `now`; `None` before the first.
  pub(crate) fn get_age(&self, now: Instant) -> Option<Duration> {
    self.read.map(|read| now.saturating_duration_since(read))
  }

  /// Reads what the `view` level schedules, joined with how `audio` hears its scene.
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
