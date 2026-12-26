use std::time::Duration;

use serde::Serialize;

use crate::sound::game_sound_gains::GameSoundGains;
use crate::sound::game_sound_heard::GameSoundHeard;
use crate::sound::game_sound_report_reading::GameSoundReportReading;

/// Level sound for agents, from one read of the audio panel, with the voices cut to its list.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GameSoundReading<'a> {
  /// Age of the read when answered, in milliseconds.
  pub(crate) age_ms: u64,
  /// Mixer gains; null when the audio's part is missing.
  pub(crate) gains: Option<GameSoundGains>,
  /// Number of quieter voices left out.
  pub(crate) unlisted_voices: usize,
  /// Joined report; null while the view shows no level.
  pub(crate) report: Option<GameSoundReportReading<'a>>,
  /// Reason the report is null; null while the view shows a level.
  pub(crate) report_absent: Option<&'static str>,
  /// Reason the audio's part is missing; null when present.
  pub(crate) audio_absent: Option<&'a str>,
}

impl<'a> GameSoundReading<'a> {
  /// Creates the reading of `heard`, read `age` ago, with at most `voices` voices.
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
