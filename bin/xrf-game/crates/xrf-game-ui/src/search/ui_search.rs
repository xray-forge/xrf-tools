use crate::search::ui_search_item::UiSearchItem;

/// Search window for a dead body, a box or a bag, like X-Ray's actor menu.
///
/// It shows the holder's `title` and items (`searched`) beside the player's items (`carried`) and carried `weight`
/// against the limit.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct UiSearch {
  pub title: String,
  pub weight: String,
  pub carried: Vec<UiSearchItem>,
  pub searched: Vec<UiSearchItem>,
}
