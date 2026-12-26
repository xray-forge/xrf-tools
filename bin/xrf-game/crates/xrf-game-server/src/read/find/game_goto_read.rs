use xrf_game_console::ConsoleAnswer;
use xrf_game_loop::LoopStepper;
use xrf_game_objects::{ObjectId, ObjectRecord, ObjectRegistry};
use xrf_game_state::GameState;

use crate::read::find::game_goto_object::GameGotoObject;
use crate::read::find::game_goto_report::GameGotoReport;
use crate::read::game_read::GameRead;
use crate::read::inspect::game_inspect_relative::GameInspectRelative;

/// Read of `goto`: the place object `id` is shown at, and the actor's graph level. The camera moves on the main thread,
/// so nothing reaches the loop.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GameGotoRead {
  pub id: ObjectId,
}

impl GameGotoRead {
  /// Copies object `id` as shown; `None` when unknown.
  fn copy(objects: &ObjectRegistry, id: ObjectId) -> Option<GameGotoObject> {
    let record: &ObjectRecord = objects.get_records().get(id)?;
    let mut shown: ObjectId = id;

    // The loop ends, as the registry refuses a cycle of holders.
    while let Some(parent) = objects.get_parent(shown) {
      shown = parent;
    }

    Some(GameGotoObject {
      name: record.name.clone(),
      level: objects.get_level(shown),
      position: objects.get_records().get(shown)?.position,
      holder: (shown != id)
        .then(|| GameInspectRelative::find(objects, shown))
        .flatten(),
    })
  }
}

impl GameRead for GameGotoRead {
  type Report = GameGotoReport;

  fn read(self, stepper: &LoopStepper<GameState>) -> GameGotoReport {
    let state: &GameState = stepper.get_state();
    let objects: &ObjectRegistry = &state.world.objects;

    GameGotoReport {
      id: self.id,
      // Read from the table that holds the object's level, so both are comparable.
      actor_level: objects.get_level(state.world.player),
      object: Self::copy(objects, self.id),
    }
  }

  /// Describes the place of the object, or the reason `goto` cannot reach it.
  fn describe(report: GameGotoReport) -> ConsoleAnswer {
    match report.find_shown() {
      Ok(object) => ConsoleAnswer::succeed(report.describe_place(object)),
      Err(reason) => ConsoleAnswer::fail(reason),
    }
  }
}
