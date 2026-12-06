use xrf_game_console::ConsoleAnswer;
use xrf_game_loop::LoopStepper;
use xrf_game_objects::{ObjectId, ObjectRecord, ObjectRegistry};

use crate::read::find::game_goto_object::GameGotoObject;
use crate::read::find::game_goto_report::GameGotoReport;
use crate::read::game_read::GameRead;
use crate::read::inspect::game_inspect_relative::GameInspectRelative;
use crate::state::game_state::GameState;

/// `goto` read: where object `id` is shown (its own or its outermost holder's place), its graph level and the actor's.
/// The console places the free camera from it on the main thread, so nothing reaches the loop.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct GameGotoRead {
  pub id: ObjectId,
}

impl GameGotoRead {
  /// Copies object `id` as shown; `None` when unknown.
  fn copy(objects: &ObjectRegistry, id: ObjectId) -> Option<GameGotoObject> {
    let record: &ObjectRecord = objects.get_records().get(id)?;
    let mut shown: ObjectId = id;

    // The registry refuses a holder that would hold itself, so the walk ends.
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
    let objects: &ObjectRegistry = &state.progress.objects;

    GameGotoReport {
      id: self.id,
      // Read from the registry the object's own level is, so the two are compared within one table.
      actor_level: objects.get_level(state.progress.player),
      object: Self::copy(objects, self.id),
    }
  }

  /// Describes where the object is shown, or why it cannot be.
  fn describe(report: GameGotoReport) -> ConsoleAnswer {
    match report.find_shown() {
      Ok(object) => ConsoleAnswer::succeed(report.describe_place(object)),
      Err(reason) => ConsoleAnswer::fail(reason),
    }
  }
}
