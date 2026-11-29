use crate::bar::developer_menu_item::DeveloperMenuItem;

/// A menu of the bar: its title and its items, in order.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DeveloperMenu {
  pub title: String,
  pub items: Vec<DeveloperMenuItem>,
}
