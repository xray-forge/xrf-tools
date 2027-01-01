use xrf_game_console::ConsoleAnswer;
use xrf_game_loop::LoopStepper;
use xrf_game_relations::RelationDefinitions;
use xrf_game_state::GameState;

use crate::read::game_read::GameRead;
use crate::read::relations::game_relation_pair::GameRelationPair;
use crate::read::relations::game_relation_reading::GameRelationReading;
use crate::read::relations::game_relation_report::GameRelationReport;
use crate::read::relations::game_relation_table::GameRelationTable;

/// Read of the `relations` commands: how the definition `name` and `other`, or every one of its kind, regard each
/// other.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct GameRelationRead {
  pub(crate) table: GameRelationTable,
  pub(crate) name: String,
  pub(crate) other: Option<String>,
}

impl GameRelationRead {
  /// Returns the relations of `name` with `other`, each way.
  ///
  /// # Errors
  ///
  /// Returns the reason for a name that nothing declares.
  fn read_pair(&self, definitions: &RelationDefinitions, other: &str) -> Result<GameRelationPair, String> {
    let read = |holder: &str, target: &str| -> Result<GameRelationReading, String> {
      GameRelationReading::of(definitions, self.table.find_pair(definitions, holder, target)?)
        .ok_or_else(|| String::from("The game has no levels to tell a relation by"))
    };

    Ok(GameRelationPair {
      other: String::from(other),
      to_other: read(&self.name, other)?,
      from_other: read(other, &self.name)?,
    })
  }
}

impl GameRead for GameRelationRead {
  type Report = Result<GameRelationReport, String>;

  fn read(self, stepper: &LoopStepper<GameState>) -> Self::Report {
    let definitions: &RelationDefinitions = &stepper.get_state().static_data.relations;

    if let Some(other) = &self.other {
      return Ok(GameRelationReport::One {
        pair: self.read_pair(definitions, other)?,
        name: self.name,
      });
    }

    // Read first, so that an undeclared name is refused even where nothing is declared.
    let own: GameRelationPair = self.read_pair(definitions, &self.name)?;
    let mut pairs: Vec<GameRelationPair> = vec![own];

    for other in self.table.list_names(definitions) {
      if other != self.name {
        pairs.push(self.read_pair(definitions, other)?);
      }
    }

    Ok(GameRelationReport::Every { name: self.name, pairs })
  }

  fn describe(report: Self::Report) -> ConsoleAnswer {
    match report {
      Ok(report) => ConsoleAnswer::succeed(report.describe()),
      Err(problem) => ConsoleAnswer::fail(problem),
    }
  }
}
