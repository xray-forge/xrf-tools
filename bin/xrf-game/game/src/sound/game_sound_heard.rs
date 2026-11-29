use xrf_audio::AudioGains;
use xrf_world::WorldSoundReport;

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
