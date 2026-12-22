use xrf_game_devtools::{DevtoolsPanelKind, DevtoolsTable};
use xrf_game_objects::ObjectId;
use xrf_game_server::GameRead;

/// What a panel listing creatures reads and how its rows say it.
pub(crate) trait GameCreatureList: 'static {
  type Read: GameRead + Copy;

  const KIND: DevtoolsPanelKind;

  /// The panel's read.
  const READ: Self::Read;

  /// What the panel says while no creature is listed.
  const EMPTY: &'static str;

  /// Returns the summary's lines.
  fn describe(report: &<Self::Read as GameRead>::Report) -> Vec<String>;

  /// Creates one row per creature, nearest first.
  fn create_table(report: &<Self::Read as GameRead>::Report) -> DevtoolsTable;

  /// Returns the creature of row `row` of the table.
  fn find_creature(report: &<Self::Read as GameRead>::Report, row: usize) -> Option<ObjectId>;

  /// Returns the text of a cell that may hold nothing.
  fn show(value: Option<String>) -> String {
    value.unwrap_or_else(|| String::from("-"))
  }
}
