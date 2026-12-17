use crate::item::ui_item_picture::UiItemPicture;

/// An item the window lists, by its host's id: its picture, the name a player reads with its section under it, where
/// it is, what it weighs, for an eatable its uses left, and its tooltip's details.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UiInventoryItem {
  pub id: u64,
  pub name: String,
  pub section: String,
  /// `None` for an item its host has no picture of.
  pub picture: Option<UiItemPicture>,
  pub place: String,
  pub weight: String,
  pub uses: Option<String>,
  /// Its tooltip's lines: cost and description.
  pub details: Vec<String>,
  /// Whether it has a use left, which shows its use button.
  pub is_usable: bool,
  /// Whether it may be dropped, which shows its drop button.
  pub is_droppable: bool,
  /// Whether it is eatable, which shows its quick slot buttons, as only eatables go to quick slots.
  pub is_eatable: bool,
}
