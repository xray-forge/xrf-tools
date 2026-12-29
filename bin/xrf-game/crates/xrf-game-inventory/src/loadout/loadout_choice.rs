use std::fmt::{Display, Formatter, Result};

use serde::{Deserialize, Serialize};

use crate::loadout::loadout_item::LoadoutItem;

/// Loadout to give: a defined one, or a list of items, as a character creation screen puts together.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LoadoutChoice {
  /// Loadout of the definitions, by its name.
  Named(String),
  /// Exactly these items.
  Items(Vec<LoadoutItem>),
}

impl Display for LoadoutChoice {
  fn fmt(&self, formatter: &mut Formatter<'_>) -> Result {
    match self {
      Self::Named(name) => write!(formatter, "loadout '{name}'"),
      Self::Items(_) => formatter.write_str("chosen list of items"),
    }
  }
}
