/// Fact of the world, as `facts list` shows it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct GameFactListRow {
  pub(crate) name: String,
  pub(crate) value: String,
  /// Default of the fact when the game has set its value.
  pub(crate) default: Option<String>,
}
