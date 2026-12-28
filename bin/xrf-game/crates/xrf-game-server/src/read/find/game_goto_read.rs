use xrf_game_console::ConsoleAnswer;
use xrf_game_loop::LoopStepper;
use xrf_game_objects::{ObjectId, ObjectRecord, ObjectRegistry};
use xrf_game_state::GameState;

use crate::read::find::game_goto_object::GameGotoObject;
use crate::read::find::game_goto_report::GameGotoReport;
use crate::read::game_object_reference::GameObjectReference;
use crate::read::game_read::GameRead;
use crate::read::inspect::game_inspect_relative::GameInspectRelative;

/// Read of `goto`: the place an object is shown at, and the actor's level. The camera moves on the main thread, so
/// nothing reaches the loop.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GameGotoRead {
  pub target: GameObjectReference,
}

impl GameGotoRead {
  /// Copies object `id` as shown; `None` when unknown.
  fn copy(state: &GameState, id: ObjectId) -> Option<GameGotoObject> {
    let objects: &ObjectRegistry = &state.world.objects;
    let record: &ObjectRecord = objects.get_records().get(id)?;
    let mut shown: ObjectId = id;

    // The loop ends, as the registry refuses a cycle of holders.
    while let Some(parent) = objects.get_parent(shown) {
      shown = parent;
    }

    Some(GameGotoObject {
      id,
      name: record.name.clone(),
      level: state
        .static_data
        .graph
        .get_level_name(objects.get_level(shown))
        .map(String::from),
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
      // Read from the table that holds the object's level, so both are comparable.
      actor_level: state
        .static_data
        .graph
        .get_level_name(objects.get_level(state.world.player))
        .map(String::from),
      object: self.target.find(objects).and_then(|id| Self::copy(state, id)),
      target: self.target,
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
