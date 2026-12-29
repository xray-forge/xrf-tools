use serde::Serialize;
use xrf_collections::BTreeMap;
use xrf_game_contract::ItemTypes;
use xrf_game_definition::DefinitionLoader;
use xrf_game_objects::EntityName;
use xrf_text::EditDistance;

use crate::loot::drop_count::DropCount;
use crate::loot::loot_count_definition::LootCountDefinition;
use crate::loot::loot_counts_definition::LootCountsDefinition;

/// Loot counts of a tree's definitions, by name.
#[derive(Clone, Debug, Default, Serialize)]
#[serde(transparent)]
pub struct LootCountsDefinitions {
  tables: BTreeMap<String, BTreeMap<EntityName, DropCount>>,
}

impl LootCountsDefinitions {
  /// Name of the ones that count what others leave out.
  pub const DEFAULT: &'static str = "default";

  /// Creates a table of `definitions` by name.
  pub fn new(definitions: impl IntoIterator<Item = (String, LootCountsDefinition)>) -> Self {
    Self {
      tables: definitions
        .into_iter()
        .map(|(name, definition)| (name, Self::create_table(definition)))
        .collect(),
    }
  }

  /// Reads every loot counts of `loader`.
  ///
  /// It is a failure to count what is no item by `items`, or up to less than the least count.
  pub fn read(loader: &mut DefinitionLoader, items: &ItemTypes) -> Self {
    let definitions: BTreeMap<String, LootCountsDefinition> = loader.read();

    for (name, definition) in &definitions {
      for (item, LootCountDefinition { min, max }) in &definition.counts {
        if items.get(&EntityName::new(item)).is_none() {
          let closest: String = EditDistance::find_closest(item, items.list_entities().map(EntityName::as_str))
            .map(|closest| format!("; did you mean '{closest}'?"))
            .unwrap_or_default();

          loader.push_failure::<LootCountsDefinition>(
            name,
            &format!("counts.{item}"),
            format!("counts an entity that is no item{closest}"),
          );
        }

        if let Some(max) = max.filter(|max| max < min) {
          loader.push_failure::<LootCountsDefinition>(
            name,
            &format!("counts.{item}.max"),
            format!("is {max}, below the least count, {min}"),
          );
        }
      }
    }

    Self::new(definitions)
  }

  /// Returns the count of `item` in the ones named `name`, else in the [`Self::DEFAULT`] ones; `None` when neither
  /// counts it. A `name` that no definition declares counts as they do.
  pub fn find(&self, name: &str, item: &EntityName) -> Option<DropCount> {
    [name, Self::DEFAULT]
      .into_iter()
      .find_map(|name| self.tables.get(name)?.get(item))
      .copied()
  }

  /// Returns whether the [`Self::DEFAULT`] ones are declared, so every name counts something.
  pub fn has_default(&self) -> bool {
    self.tables.contains_key(Self::DEFAULT)
  }

  /// Returns the number of definitions.
  pub fn count(&self) -> usize {
    self.tables.len()
  }

  fn create_table(definition: LootCountsDefinition) -> BTreeMap<EntityName, DropCount> {
    definition
      .counts
      .into_iter()
      .map(|(item, LootCountDefinition { min, max })| {
        (
          EntityName::new(&item),
          DropCount {
            min: f32::from(min),
            max: f32::from(max.unwrap_or(min)),
          },
        )
      })
      .collect()
  }
}
