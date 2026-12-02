use crate::bar::developer_menu_item::DeveloperMenuItem;

/// Bar menu: title and items in order.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DeveloperMenu {
  pub title: String,
  pub items: Vec<DeveloperMenuItem>,
}
