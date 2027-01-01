use xrf_game_console::ConsoleAnswer;
use xrf_game_loop::LoopStepper;
use xrf_game_objects::ObjectId;
use xrf_game_relations::Relations;
use xrf_game_state::GameState;

use crate::read::game_object_reference::GameObjectReference;
use crate::read::game_read::GameRead;
use crate::read::relations::game_object_relation_report::GameObjectRelationReport;
use crate::read::relations::game_object_relation_subject::GameObjectRelationSubject;
use crate::read::relations::game_relation_reading::GameRelationReading;

/// Read of how two objects regard each other, for `relations object` and agents.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct GameObjectRelationRead {
  object: GameObjectReference,
  /// The player when `None`.
  other: Option<GameObjectReference>,
}

impl GameObjectRelationRead {
  /// Reads what a console line or an agent wrote, where no `other` is the player.
  ///
  /// # Errors
  ///
  /// Returns the reason for a number that no object has as its id.
  pub fn parse(object: &str, other: Option<&str>) -> Result<Self, String> {
    Ok(Self {
      object: GameObjectReference::parse(object)?,
      other: other.map(GameObjectReference::parse).transpose()?,
    })
  }

  /// Finds the object that `target` names.
  ///
  /// # Errors
  ///
  /// Returns the reason when there is none.
  fn find(relations: &Relations<'_>, target: &GameObjectReference) -> Result<GameObjectRelationSubject, String> {
    target
      .find(relations.objects)
      .and_then(|id| GameObjectRelationSubject::of(relations, id))
      .ok_or_else(|| target.describe_missing())
  }
}

impl GameRead for GameObjectRelationRead {
  type Report = Result<GameObjectRelationReport, String>;

  fn read(self, stepper: &LoopStepper<GameState>) -> Self::Report {
    let state: &GameState = stepper.get_state();
    let relations: Relations<'_> = state.get_relations();
    let object: GameObjectRelationSubject = Self::find(&relations, &self.object)?;
    let other: GameObjectRelationSubject = Self::find(
      &relations,
      &self.other.unwrap_or(GameObjectReference::Id(state.world.player)),
    )?;
    let read = |holder: ObjectId, target: ObjectId| GameRelationReading::of_objects(&relations, holder, target);

    Ok(GameObjectRelationReport {
      to_other: read(object.id, other.id),
      from_other: read(other.id, object.id),
      object,
      other,
    })
  }

  fn describe(report: Self::Report) -> ConsoleAnswer {
    match report {
      Ok(report) => ConsoleAnswer::succeed(report.describe()),
      Err(problem) => ConsoleAnswer::fail(problem),
    }
  }
}
