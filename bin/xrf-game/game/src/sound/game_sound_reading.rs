use std::time::Duration;

use serde::Serialize;
use xrf_world::WorldSoundReport;

use crate::sound::game_sound_gains::GameSoundGains;
use crate::sound::game_sound_heard::GameSoundHeard;

/// What the audio panel shows, as an agent reads it from one sound read: how long ago it was made, the gains the mixer
/// plays at, and the joined report as the world serializes it, its voices cut to those listed in the panel's order with
/// how many were left out; and why nothing is heard or why the audio's side is missing.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct GameSoundReading {
  /// How long before the answer the read was made: reads are made at most once a period, the last one answered within
  /// it.
  pub age_ms: u64,
  /// The gains the mixer plays at, null where the audio's side is missing.
  pub gains: Option<GameSoundGains>,
  /// How many of the quieter voices the report's list leaves out.
  pub unlisted_voices: usize,
  /// The joined report, null while the view shows no level.
  pub report: Option<WorldSoundReport>,
  /// Why the report is null, null while the view shows a level.
  pub report_absent: Option<&'static str>,
  /// Why the audio's side is missing from the report, null where it joined.
  pub audio_absent: Option<String>,
}

impl GameSoundReading {
  /// The reading of `heard`, made `age` ago, its report listing at most `voices` voices.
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
