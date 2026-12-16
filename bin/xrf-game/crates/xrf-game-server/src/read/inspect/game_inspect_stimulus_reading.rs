use serde::Serialize;

use crate::read::inspect::game_inspect_relative::GameInspectRelative;
use crate::read::inspect::game_inspect_stimulus::GameInspectStimulus;

/// One fact an inspected creature remembers as agents read it. A view because the behaviour crate has no serde.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct GameInspectStimulusReading<'a> {
  /// Id of the creature met, held by the registry or not.
  pub(crate) subject_id: u64,
  /// The creature met; null once the registry let it go.
  pub(crate) subject: Option<&'a GameInspectRelative>,
  /// Sense it was met by: `hit`, struck by the subject, or the sound it was heard making: `step`, `collision`,
  /// `weaponDraw`, `weaponHolster`, `weaponShot`, `weaponEmptyClick`, `weaponReload` or `itemUse`.
  pub(crate) sense: &'static str,
  /// Tick it was met at.
  pub(crate) tick: u64,
  /// Where the subject stood at that tick, in metres.
  pub(crate) position_m: [f32; 3],
  /// Strength in the sense's own measure: a hit's power before any armour, or how strong a sound came, weighed
  /// by the listener's hearing.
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
