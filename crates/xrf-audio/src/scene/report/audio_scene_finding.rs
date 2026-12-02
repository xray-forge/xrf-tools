/// A sound a scene could not play, and why: it could not be read or decoded, or no voice was left for it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AudioSceneFinding {
  pub sound: String,
  pub reason: String,
}

impl AudioSceneFinding {
  /// Notes in `findings` that `sound` was refused for `reason`, once a sound however many emitters play it.
  pub(crate) fn record(findings: &mut Vec<Self>, sound: &str, reason: String) {
    if !findings.iter().any(|finding| *finding.sound == *sound) {
      findings.push(Self {
        sound: sound.to_owned(),
        reason,
      });
    }
  }
}
