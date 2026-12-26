use std::time::{Duration, Instant};

use xrf_level_presentation::LevelSoundReport;
use xrf_world::WorldSceneSound;

use crate::sound::game_sound_heard::GameSoundHeard;
use crate::sound::game_sound_server::GameSoundServer;
use crate::sound::game_sound_view::GameSoundView;

/// Reads the level's sound for a developer panel, at most once per period.
///
/// It joins the world's report, copied under the world lock, with the audio's description of the scene. The read runs
/// on the calling thread: the copy covers a few dozen voices, and the audio's control thread answers within its tick.
/// On a populated level both took under 0.2 ms at worst.
pub struct GameSoundRead {
  /// Shortest time between two reads.
  period: Duration,
  /// Time of the last read; `None` before the first.
  read: Option<Instant>,
  heard: GameSoundHeard,
}

impl GameSoundRead {
  /// Creates a read that runs at most once every `period`.
  pub fn every(period: Duration) -> Self {
    Self {
      period,
      read: None,
      heard: GameSoundHeard::default(),
    }
  }

  /// Reads the level of `view` and its scene in `audio` when the period has passed, returning whether it did.
  pub fn read_if_due(&mut self, view: &dyn GameSoundView, audio: &dyn GameSoundServer, now: Instant) -> bool {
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

  /// Returns the result of the last read; empty before the first.
  pub fn get_heard(&self) -> &GameSoundHeard {
    &self.heard
  }

  /// Returns the age of the last read at `now`, or `None` before the first.
  pub fn get_age(&self, now: Instant) -> Option<Duration> {
    self.read.map(|read| now.saturating_duration_since(read))
  }

  /// Reads the level's sound from `view`, joined with its scene in `audio`.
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
