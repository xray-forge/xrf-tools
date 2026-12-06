use std::time::Duration;

use serde::Serialize;
use xrf_world::WorldSoundReport;

use crate::sound::game_sound_gains::GameSoundGains;
use crate::sound::game_sound_heard::GameSoundHeard;

/// Audio panel as agents read it from one sound read: age, mixer gains and the joined report with voices cut to the
/// panel list and a count of the rest, or why nothing is heard or the audio side is missing.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct GameSoundReading {
  /// Age of the read at the answer; reads happen at most once per period.
  pub age_ms: u64,
  /// Mixer gains; null when the audio side is missing.
  pub gains: Option<GameSoundGains>,
  /// Count of quieter voices left out of the list.
  pub unlisted_voices: usize,
  /// Joined report; null while the view shows no level.
  pub report: Option<WorldSoundReport>,
  /// Reason the report is null; null while the view shows a level.
  pub report_absent: Option<&'static str>,
  /// Reason the audio side is missing; null when joined.
  pub audio_absent: Option<String>,
}

impl GameSoundReading {
  /// Creates the reading of `heard`, made `age` ago, listing at most `voices` voices.
  pub(crate) fn of(heard: &GameSoundHeard, age: Duration, voices: usize) -> Self {
    let report: Option<WorldSoundReport> = heard.report.as_ref().map(|report| WorldSoundReport {
      voices: heard.list_voices(voices).into_iter().cloned().collect(),
      ..report.clone()
    });

    Self {
      age_ms: u64::try_from(age.as_millis()).unwrap_or(u64::MAX),
      gains: heard.gains.as_ref().map(GameSoundGains::of),
      unlisted_voices: heard.count_unlisted(voices),
      report,
      report_absent: heard.report.is_none().then_some(GameSoundHeard::NO_LEVEL),
      audio_absent: heard.unheard.clone(),
    }
  }
}
