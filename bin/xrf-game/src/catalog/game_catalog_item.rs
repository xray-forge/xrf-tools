use crate::catalog::game_item_category::GameItemCategory;
use crate::catalog::game_item_picture::GameItemPicture;

/// An item section as the catalog lists it: what shows it to a person, never what plays it.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct GameCatalogItem {
  pub(crate) section: String,
  pub(crate) category: GameItemCategory,
  /// The `class` key as the section spells it.
  pub(crate) class: String,
  /// Its `inv_name` in the tree's language, else the section.
  pub(crate) name: String,
  /// Its `description` in the tree's language, as lines; empty for none.
  pub(crate) description: Vec<String>,
  /// Kilograms (`inv_weight`).
  pub(crate) weight: f32,
  pub(crate) cost: u32,
  pub(crate) picture: GameItemPicture,
}

impl GameCatalogItem {
  /// The weight and cost in one line, as a row's brief: `2.50 kg, 1200 RU`.
  pub(crate) fn describe_brief(&self) -> String {
    format!("{:.2} kg, {} RU", self.weight, self.cost)
  }

  /// Splits a string table's text into the lines it shows as: at the engine's literal `\n` and at line breaks, its
  /// `%c[colour]` tags left out, blank lines dropped.
  pub(crate) fn split_text(text: &str) -> Vec<String> {
    let mut plain: String = String::with_capacity(text.len());
    let mut rest: &str = text;

    while let Some(start) = rest.find("%c[") {
      plain.push_str(&rest[..start]);

      rest = match rest[start..].find(']') {
        Some(end) => &rest[start + end + 1..],
        None => "",
      };
    }

    plain.push_str(rest);
    plain
      .replace("\\n", "\n")
      .lines()
      .map(str::trim)
      .filter(|line| !line.is_empty())
      .map(String::from)
      .collect()
  }
}
