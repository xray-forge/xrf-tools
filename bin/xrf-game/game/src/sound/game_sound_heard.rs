use std::cmp::Ordering;

use xrf_audio::AudioGains;
use xrf_world::{WorldSoundReport, WorldSoundVoiceReport};

/// Result of one shown level sound read: the world report joined with the audio side when it answered, or why not.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct GameSoundHeard {
  /// World report joined with the audio side; `None` while the view shows no level.
  pub report: Option<WorldSoundReport>,
  /// Master and bus mixer gains; `None` when the audio did not answer.
  pub gains: Option<AudioGains>,
  /// Reason the audio side is missing, a scene not yet taken or no answer; `None` when joined.
  pub unheard: Option<String>,
}

impl GameSoundHeard {
  /// Text when the view shows no level.
  pub(crate) const NO_LEVEL: &'static str = "No level shown: nothing is heard";

  /// Returns at most `most` report voices, loudest first, unheard ones after, ties nearest first then by id, so rows
  /// stay stable between reads; empty while the view shows no level.
  pub(crate) fn list_voices(&self, most: usize) -> Vec<&WorldSoundVoiceReport> {
    let mut sorted: Vec<&WorldSoundVoiceReport> = self
      .report
      .as_ref()
      .map_or_else(Vec::new, |report| report.voices.iter().collect());

    sorted.sort_by(|left, right| Self::compare_voices(left, right));
    sorted.truncate(most);
    sorted
  }

  /// Returns how many report voices `list_voices` leaves out for `most`.
  pub(crate) fn count_unlisted(&self, most: usize) -> usize {
    self
      .report
      .as_ref()
      .map_or(0, |report| report.voices.len().saturating_sub(most))
  }

  /// Orders voices louder first and heard before unheard, ties nearer first with a 2D sound nearest, then by id.
  fn compare_voices(left: &WorldSoundVoiceReport, right: &WorldSoundVoiceReport) -> Ordering {
    let gain = |voice: &WorldSoundVoiceReport| voice.gain.unwrap_or(f32::NEG_INFINITY);
    let distance = |voice: &WorldSoundVoiceReport| voice.distance.unwrap_or(0.0);

    gain(right)
      .total_cmp(&gain(left))
      .then_with(|| distance(left).total_cmp(&distance(right)))
      .then_with(|| left.id.cmp(&right.id))
  }
}
