use xrf_game_devtools::{DevtoolsPanelKind, DevtoolsTable};
use xrf_game_objects::ObjectId;
use xrf_game_server::GameRead;

/// Contract of a creature list: the loop read behind it and the table of its rows.
pub(crate) trait GameCreatureList: 'static {
  type Read: GameRead + Copy;

  const KIND: DevtoolsPanelKind;

  /// Read the panel sends to the loop.
  const READ: Self::Read;

  /// Message shown while no creature is listed.
  const EMPTY: &'static str;

  /// Describes the report's summary.
  fn describe(report: &<Self::Read as GameRead>::Report) -> Vec<String>;

  /// Creates the table, one row per creature, nearest first.
  fn create_table(report: &<Self::Read as GameRead>::Report) -> DevtoolsTable;

  /// Returns the creature of table row `row`.
  fn find_creature(report: &<Self::Read as GameRead>::Report, row: usize) -> Option<ObjectId>;

  /// Formats a cell that may be empty.
  fn show(value: Option<String>) -> String {
    value.unwrap_or_else(|| String::from("-"))
  }
}
