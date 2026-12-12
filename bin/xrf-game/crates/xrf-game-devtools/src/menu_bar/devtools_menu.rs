use crate::menu_bar::devtools_menu_item::DevtoolsMenuItem;

/// Menu bar menu: title and items in order.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DevtoolsMenu {
  pub title: String,
  pub items: Vec<DevtoolsMenuItem>,
}
