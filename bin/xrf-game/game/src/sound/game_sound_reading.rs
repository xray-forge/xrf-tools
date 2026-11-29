use std::time::Duration;

use serde::Serialize;
use xrf_world::WorldSoundReport;

use crate::sound::game_sound_gains::GameSoundGains;
use crate::sound::game_sound_heard::GameSoundHeard;

/// What the audio panel shows, as an agent reads it from one sound read: how long ago it was made, why nothing is heard
/// or why the audio's side is missing, the gains the mixer plays at, and the joined report as the world serializes it,
/// its voices cut to those listed in the panel's order with how many were left out.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct GameSoundReading {
  /// How long before the answer the read was made: reads are made at most once a period, the last one answered within
  /// it.
  pub age_ms: u64,
  /// Why nothing is heard, none while the view shows a level.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub absent: Option<&'static str>,
  /// Why the audio's side is missing from the report, none where it joined.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub unheard: Option<String>,
  pub gains: Option<GameSoundGains>,
  /// How many of the quieter voices the report's list leaves out.
  pub unlisted_voices: usize,
  pub report: Option<WorldSoundReport>,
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
      absent: heard.report.is_none().then_some(GameSoundHeard::NO_LEVEL),
      unheard: heard.unheard.clone(),
      gains: heard.gains.as_ref().map(GameSoundGains::of),
      unlisted_voices: heard.count_unlisted(voices),
      report,
    }
  }
}
