use std::time::Duration;

use xrf_game_behaviour::{Sense, Stimulus};
use xrf_game_loop::LoopTime;
use xrf_game_objects::{ObjectId, ObjectRegistry};
use xrf_math::glam::Vec3;

use crate::read::inspect::game_inspect_relative::GameInspectRelative;

/// Stimulus an inspected creature remembers, with its subject and age.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct GameInspectStimulus {
  pub(crate) subject_id: ObjectId,
  /// Subject of the stimulus; `None` when the registry no longer has it.
  pub(crate) subject: Option<GameInspectRelative>,
  pub(crate) sense: Sense,
  pub(crate) tick: u64,
  /// Loop time from the tick of the stimulus to the read.
  pub(crate) age: Duration,
  /// Position of the subject at the tick of the stimulus.
  pub(crate) position: Vec3,
  pub(crate) strength: f32,
}

impl GameInspectStimulus {
  /// Copies `stimulus` with its age at `time` and its subject from `objects`.
  pub(crate) fn of(stimulus: &Stimulus, objects: &ObjectRegistry, time: &LoopTime) -> Self {
    let ticks: u64 = time.tick.saturating_sub(stimulus.tick);

    Self {
      subject_id: stimulus.subject,
      subject: GameInspectRelative::find(objects, stimulus.subject),
      sense: stimulus.sense,
      tick: stimulus.tick,
      age: time.step.saturating_mul(u32::try_from(ticks).unwrap_or(u32::MAX)),
      position: stimulus.position,
      strength: stimulus.strength,
    }
  }

  /// Describes the stimulus in two lines: sense, age and subject, then strength, place and tick.
  pub(crate) fn describe(&self) -> [String; 2] {
    let subject: String = self.subject.as_ref().map_or_else(
      || format!("{}, let go since", self.subject_id),
      GameInspectRelative::describe,
    );

    [
      format!(
        "{}, {:.1} s ago: {subject}",
        self.sense.get_name(),
        self.age.as_secs_f32()
      ),
      format!(
        "  strength {:.2}, at x {:.2} y {:.2} z {:.2}, tick {}",
        self.strength, self.position.x, self.position.y, self.position.z, self.tick
      ),
    ]
  }
}
