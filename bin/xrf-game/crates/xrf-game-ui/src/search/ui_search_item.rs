/// An item one side of the search window lists, by its host's id: its name, what it weighs and, for an eatable, its uses
/// left.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UiSearchItem {
  pub id: u64,
  pub name: String,
  pub weight: String,
  pub uses: Option<String>,
  /// Whether it may change sides, which shows its button.
  pub is_movable: bool,
}
