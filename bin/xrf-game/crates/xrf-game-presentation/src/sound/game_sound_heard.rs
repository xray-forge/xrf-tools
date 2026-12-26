use std::cmp::Ordering;

use xrf_audio::AudioGains;
use xrf_world::{WorldSoundReport, WorldSoundVoiceReport};

/// Result of one read of the shown level's sound.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct GameSoundHeard {
  /// World's report joined with the audio's; `None` while the view shows no level.
  pub report: Option<WorldSoundReport>,
  /// Mixer gains; `None` when the audio did not answer.
  pub gains: Option<AudioGains>,
  /// Reason the audio's part is missing: it has not taken the scene, or did not answer. `None` when present.
  pub unheard: Option<String>,
}

impl GameSoundHeard {
  /// Text while the view shows no level.
  pub const NO_LEVEL: &'static str = "No level shown: nothing is heard";

  /// Returns at most `most` voices, loudest first and unheard ones last; empty while the view shows no level.
  ///
  /// Ties are ordered by distance, then by id, so rows stay stable between reads.
  pub fn list_voices(&self, most: usize) -> Vec<&WorldSoundVoiceReport> {
    let mut sorted: Vec<&WorldSoundVoiceReport> = self
      .report
      .as_ref()
      .map_or_else(Vec::new, |report| report.voices.iter().collect());

    sorted.sort_by(|left, right| Self::compare_voices(left, right));
    sorted.truncate(most);
    sorted
  }

  /// Returns the number of voices [`Self::list_voices`] leaves out for `most`.
  pub fn count_unlisted(&self, most: usize) -> usize {
    self
      .report
      .as_ref()
      .map_or(0, |report| report.voices.len().saturating_sub(most))
  }

  /// Orders heard voices before unheard and louder first, then nearer first with 2D sounds nearest, then by id.
  fn compare_voices(left: &WorldSoundVoiceReport, right: &WorldSoundVoiceReport) -> Ordering {
    let gain = |voice: &WorldSoundVoiceReport| voice.gain.unwrap_or(f32::NEG_INFINITY);
    let distance = |voice: &WorldSoundVoiceReport| voice.distance.unwrap_or(0.0);

    gain(right)
      .total_cmp(&gain(left))
      .then_with(|| distance(left).total_cmp(&distance(right)))
      .then_with(|| left.id.cmp(&right.id))
  }
}
