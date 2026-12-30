use std::sync::Arc;

use xrf_game_contract::ItemType;
use xrf_game_objects::EntityName;
use xrf_icon_renderer::IconRenderConfig;
use xrf_item::Item;

/// Item of the catalog, with everything a screen shows of it.
#[derive(Clone, Debug, PartialEq)]
pub struct GameCatalogItem {
  /// Entity whose objects are the item.
  pub entity: EntityName,
  /// Config section, category and icon of the item.
  pub item: Item,
  /// Drawing of its icon from a model, or `None` when its configs forbid it.
  pub render: Option<IconRenderConfig>,
  /// Nodes that its model hides with nothing fitted to it.
  pub hidden_nodes: Vec<Arc<str>>,
  /// Type of the item, by which systems choose their rules for it.
  pub r#type: ItemType,
  /// Name in the tree's language, or the entity when there is none.
  pub name: String,
  /// Lines of its description in the tree's language; empty for none.
  pub description: Vec<String>,
  /// Weight in kilograms.
  pub weight: f32,
  pub cost: u32,
}

impl GameCatalogItem {
  /// Returns the weight and cost in one line, as `2.50 kg, 1200 RU`.
  pub fn describe_brief(&self) -> String {
    format!("{:.2} kg, {} RU", self.weight, self.cost)
  }

  /// Splits a string table's text into lines at the engine's literal `\n` and at line breaks.
  ///
  /// `%c[colour]` tags and blank lines are dropped.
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
