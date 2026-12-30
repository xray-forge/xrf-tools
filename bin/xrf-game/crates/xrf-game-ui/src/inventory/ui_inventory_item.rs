use crate::item::ui_item_picture::UiItemPicture;

/// Item in the inventory window, identified by its host's id.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UiInventoryItem {
  pub id: u64,
  pub name: String,
  pub entity: String,
  /// Picture of the item; `None` when the host has none.
  pub picture: Option<UiItemPicture>,
  pub place: String,
  pub weight: String,
  pub uses: Option<String>,
  /// Number of items in it, which shows the open button; `None` for an item that holds none.
  pub contents: Option<usize>,
  /// Tooltip lines: cost and description.
  pub details: Vec<String>,
  /// Whether a use is left, which shows the use button.
  pub is_usable: bool,
  /// Whether the item may be dropped, which shows the drop button.
  pub is_droppable: bool,
  /// Whether the item is eatable, which shows its quick slot buttons, since quick slots take only eatables.
  pub is_eatable: bool,
}
