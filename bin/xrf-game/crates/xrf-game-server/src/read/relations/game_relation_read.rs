use xrf_game_console::ConsoleAnswer;
use xrf_game_loop::LoopStepper;
use xrf_game_relations::RelationTable;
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
  fn read_pair(&self, table: &RelationTable, other: &str) -> Result<GameRelationPair, String> {
    let kind: &str = self.table.get_kind();
    let read = |holder: &str, target: &str| -> Result<GameRelationReading, String> {
      table
        .find(holder, target)
        .map(|relation| GameRelationReading::new(&relation, kind))
        .ok_or_else(|| {
          let unknown: &str = if table.contains(holder) { target } else { holder };
          let advice: String = table
            .find_closest(unknown)
            .map(|closest| format!("; did you mean '{closest}'?"))
            .unwrap_or_default();

          format!("Nothing declares [{kind}.{unknown}]{advice}")
        })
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
    let table: &RelationTable = self.table.get(&stepper.get_state().static_data.relations);

    if let Some(other) = &self.other {
      return Ok(GameRelationReport::One {
        pair: self.read_pair(table, other)?,
        name: self.name,
      });
    }

    // Read first, so that an undeclared name is refused even where nothing is declared.
    let own: GameRelationPair = self.read_pair(table, &self.name)?;
    let mut pairs: Vec<GameRelationPair> = vec![own];

    for other in table.iter_names().filter(|other| *other != self.name) {
      pairs.push(self.read_pair(table, other)?);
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
