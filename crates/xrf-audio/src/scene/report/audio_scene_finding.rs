/// Sound a scene could not play, with the reason: it could not be read or decoded, or no voice was free.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AudioSceneFinding {
  pub sound: String,
  pub reason: String,
}

impl AudioSceneFinding {
  /// Records in `findings` that `sound` was refused for `reason`, once per sound however many emitters play it.
  pub(crate) fn record(findings: &mut Vec<Self>, sound: &str, reason: String) {
    if !findings.iter().any(|finding| *finding.sound == *sound) {
      findings.push(Self {
        sound: sound.to_owned(),
        reason,
      });
    }
  }
}
