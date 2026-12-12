/// An item the window lists, by its host's id: its name, where it is, what it weighs and, for an eatable, its uses
/// left.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UiInventoryItem {
  pub id: u64,
  pub name: String,
  pub place: String,
  pub weight: String,
  pub uses: Option<String>,
  /// Whether it has a use left, which shows its use button.
  pub is_usable: bool,
  /// Whether it is eatable, which shows its quick slot buttons, as only eatables go to quick slots.
  pub is_eatable: bool,
}
