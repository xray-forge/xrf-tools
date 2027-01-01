use serde::Serialize;
use xrf_game_behaviour::Stimulus;
use xrf_game_loop::LoopTime;
use xrf_game_objects::{ObjectId, ObjectRegistry};

use crate::read::game_id_number::GameIdNumber;
use crate::read::inspect::game_inspect_relative::GameInspectRelative;

/// Stimulus an inspected creature remembers, with its subject and age.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct GameInspectStimulus {
  /// Id of the subject, kept even when the registry no longer has it.
  #[serde(serialize_with = "GameIdNumber::serialize")]
  pub(crate) subject_id: ObjectId,
  /// Subject of the stimulus; null when the registry no longer has it.
  pub(crate) subject: Option<GameInspectRelative>,
  /// Sense of the stimulus: `hit`, or a heard sound: `step`, `collision`, `weaponDraw`, `weaponHolster`, `weaponShot`,
  /// `weaponEmptyClick`, `weaponReload` or `itemUse`.
  pub(crate) sense: &'static str,
  /// Tick of the stimulus.
  pub(crate) tick: u64,
  /// Simulated seconds from that tick to the read.
  pub(crate) age_s: f32,
  /// Position of the subject at that tick, in metres.
  pub(crate) position_m: [f32; 3],
  /// Strength: a hit's power before armour, or a sound's loudness scaled by the listener's hearing.
  pub(crate) strength: f32,
}

impl GameInspectStimulus {
  /// Copies `stimulus` with its age at `time` and its subject from `objects`.
  pub(crate) fn of(stimulus: &Stimulus, objects: &ObjectRegistry, time: &LoopTime) -> Self {
    let ticks: u64 = time.tick.saturating_sub(stimulus.tick);

    Self {
      subject_id: stimulus.subject,
      subject: GameInspectRelative::find(objects, stimulus.subject),
      sense: stimulus.sense.get_name(),
      tick: stimulus.tick,
      age_s: time
        .step
        .saturating_mul(u32::try_from(ticks).unwrap_or(u32::MAX))
        .as_secs_f32(),
      position_m: stimulus.position.to_array(),
      strength: stimulus.strength,
    }
  }

  /// Describes the stimulus in two lines: sense, age and subject, then strength, place and tick.
  pub(crate) fn describe(&self) -> [String; 2] {
    let subject: String = self.subject.as_ref().map_or_else(
      || format!("{}, let go since", self.subject_id),
      GameInspectRelative::describe,
    );

    let [x, y, z]: [f32; 3] = self.position_m;

    [
      format!("{}, {:.1} s ago: {subject}", self.sense, self.age_s),
      format!(
        "  strength {:.2}, at x {x:.2} y {y:.2} z {z:.2}, tick {}",
        self.strength, self.tick
      ),
    ]
  }
}
