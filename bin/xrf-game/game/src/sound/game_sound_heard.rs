use std::cmp::Ordering;

use xrf_audio::AudioGains;
use xrf_world::{WorldSoundReport, WorldSoundVoiceReport};

/// What one read found the level shown playing: the world's report, joined with how the audio hears it where the
/// audio answered, and why it did not where it did not.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct GameSoundHeard {
  /// The world's report, joined with the audio's; none while the view shows no level.
  pub report: Option<WorldSoundReport>,
  /// The master and bus gains the audio says its mixer plays at; none where it did not answer.
  pub gains: Option<AudioGains>,
  /// Why the audio's side is missing from the report: its scene not yet taken, or the audio not answering; none where
  /// it joined.
  pub unheard: Option<String>,
}

impl GameSoundHeard {
  /// Why nothing is heard while the view shows no level.
  pub(crate) const NO_LEVEL: &'static str = "No level shown: nothing is heard";

  /// The report's voices, at most `most`, the loudest first, those the audio has not heard yet after, equals the
  /// nearer first, then by id, so the rows hold still between reads; none while the view shows no level.
  pub(crate) fn list_voices(&self, most: usize) -> Vec<&WorldSoundVoiceReport> {
    let mut sorted: Vec<&WorldSoundVoiceReport> = self
      .report
      .as_ref()
      .map_or_else(Vec::new, |report| report.voices.iter().collect());

    sorted.sort_by(|left, right| Self::compare_voices(left, right));
    sorted.truncate(most);
    sorted
  }

  /// How many of the report's voices `list_voices` leaves out for `most`.
  pub(crate) fn count_unlisted(&self, most: usize) -> usize {
    self
      .report
      .as_ref()
      .map_or(0, |report| report.voices.len().saturating_sub(most))
  }

  /// The louder first, one the audio has not heard after one it has; equals the nearer first, a 2D sound at the
  /// listener nearest; then by id.
  fn compare_voices(left: &WorldSoundVoiceReport, right: &WorldSoundVoiceReport) -> Ordering {
    let gain = |voice: &WorldSoundVoiceReport| voice.gain.unwrap_or(f32::NEG_INFINITY);
    let distance = |voice: &WorldSoundVoiceReport| voice.distance.unwrap_or(0.0);

    gain(right)
      .total_cmp(&gain(left))
      .then_with(|| distance(left).total_cmp(&distance(right)))
      .then_with(|| left.id.cmp(&right.id))
  }
}
