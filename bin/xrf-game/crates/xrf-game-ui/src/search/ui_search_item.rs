/// Item on one side of the search window, identified by its host's id.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UiSearchItem {
  pub id: u64,
  pub name: String,
  pub weight: String,
  pub uses: Option<String>,
  /// Number of items in it, which shows the open button; `None` for an item that cannot be opened here.
  pub contents: Option<usize>,
  /// Whether the item may change sides, which shows its button.
  pub is_movable: bool,
}
