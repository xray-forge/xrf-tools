use std::time::Duration;

use serde::Serialize;

use crate::sound::game_sound_gains::GameSoundGains;
use crate::sound::game_sound_heard::GameSoundHeard;
use crate::sound::game_sound_report_reading::GameSoundReportReading;

/// Audio panel as agents read it from one sound read: age, mixer gains and the joined report with voices cut to the
/// panel list and a count of the rest, or why nothing is heard or the audio side is missing.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GameSoundReading<'a> {
  /// Age of the read at the answer; reads happen at most once per period.
  pub(crate) age_ms: u64,
  /// Mixer gains; null when the audio side is missing.
  pub(crate) gains: Option<GameSoundGains>,
  /// Count of quieter voices left out of the list.
  pub(crate) unlisted_voices: usize,
  /// Joined report, its places and times named with their units; null while the view shows no level.
  pub(crate) report: Option<GameSoundReportReading<'a>>,
  /// Reason the report is null; null while the view shows a level.
  pub(crate) report_absent: Option<&'static str>,
  /// Reason the audio side is missing; null when joined.
  pub(crate) audio_absent: Option<&'a str>,
}

impl<'a> GameSoundReading<'a> {
  /// Creates the reading of `heard`, made `age` ago, listing at most `voices` voices.
  pub fn of(heard: &'a GameSoundHeard, age: Duration, voices: usize) -> Self {
    Self {
      age_ms: u64::try_from(age.as_millis()).unwrap_or(u64::MAX),
      gains: heard.gains.as_ref().map(GameSoundGains::of),
      unlisted_voices: heard.count_unlisted(voices),
      report: heard
        .report
        .as_ref()
        .map(|report| GameSoundReportReading::of(report, heard.list_voices(voices))),
      report_absent: heard.report.is_none().then_some(GameSoundHeard::NO_LEVEL),
      audio_absent: heard.unheard.as_deref(),
    }
  }
}
