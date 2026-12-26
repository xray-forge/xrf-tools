use serde::Serialize;

use crate::read::inspect::game_inspect_relative::GameInspectRelative;
use crate::read::inspect::game_inspect_stimulus::GameInspectStimulus;

/// Stimulus an inspected creature remembers, as agents read it.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct GameInspectStimulusReading<'a> {
  /// Id of the subject, kept even when the registry no longer has it.
  pub(crate) subject_id: u64,
  /// Subject of the stimulus; null when the registry no longer has it.
  pub(crate) subject: Option<&'a GameInspectRelative>,
  /// Sense of the stimulus: `hit`, or a heard sound: `step`, `collision`, `weaponDraw`, `weaponHolster`, `weaponShot`,
  /// `weaponEmptyClick`, `weaponReload` or `itemUse`.
  pub(crate) sense: &'static str,
  /// Tick of the stimulus.
  pub(crate) tick: u64,
  /// Position of the subject at that tick, in metres.
  pub(crate) position_m: [f32; 3],
  /// Strength: a hit's power before armour, or a sound's loudness scaled by the listener's hearing.
  pub(crate) strength: f32,
}

impl<'a> GameInspectStimulusReading<'a> {
  /// Creates the reading of `stimulus`.
  pub(crate) fn of(stimulus: &'a GameInspectStimulus) -> Self {
    Self {
      subject_id: stimulus.subject_id.get_raw(),
      subject: stimulus.subject.as_ref(),
      sense: stimulus.sense.get_name(),
      tick: stimulus.tick,
      position_m: stimulus.position.to_array(),
      strength: stimulus.strength,
    }
  }
}
