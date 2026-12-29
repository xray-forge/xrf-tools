use serde::Serialize;
use xrf_collections::{BTreeMap, HashMap};
use xrf_game_contract::{EntityReferences, ItemKind, ItemType, ItemTypes};
use xrf_game_definition::{DefinitionChoice, DefinitionLoader};
use xrf_game_objects::EntityName;

use crate::item::item_definition::ItemDefinition;

/// Items of a game by entity, read once with its definitions. Spawns, supplies and the ammo of a weapon name items by
/// entity.
#[derive(Clone, Debug, Default, Serialize)]
pub struct ItemDefinitions {
  items: HashMap<EntityName, ItemDefinition>,
  /// Type of each item, for the systems that ask nothing else of one.
  #[serde(skip)]
  types: ItemTypes,
  /// Ammo of each weapon. A new weapon takes the first.
  ammo_classes: HashMap<EntityName, Vec<EntityName>>,
}

impl ItemDefinitions {
  /// Creates a table of `items` by entity, without ammo for any weapon.
  pub fn new(items: impl IntoIterator<Item = (EntityName, ItemDefinition)>) -> Self {
    let items: HashMap<EntityName, ItemDefinition> = items.into_iter().collect();

    Self {
      types: ItemTypes::new(items.iter().map(|(entity, item)| (entity.clone(), item.r#type))),
      items,
      ammo_classes: HashMap::new(),
    }
  }

  /// Sets the ammo of the weapon of `entity`.
  pub fn with_ammo_classes(mut self, entity: &EntityName, ammo_classes: Vec<EntityName>) -> Self {
    self.ammo_classes.insert(entity.clone(), ammo_classes);
    self
  }

  /// Reads every item of `loader`, without ammo for any weapon. `references` are those of the entities.
  ///
  /// Reports a failure for an ammo box without a size, and for a size on anything else.
  pub fn read(loader: &mut DefinitionLoader, references: &EntityReferences<ItemKind>) -> Self {
    let definitions: BTreeMap<String, ItemDefinition> = loader.read::<ItemDefinition>();

    for (name, definition) in &definitions {
      let is_ammo: bool = definition.r#type == ItemType::Ammo;

      match definition.box_size {
        None if is_ammo => {
          loader.push_failure::<ItemDefinition>(name, "box_size", String::from("is missing, and the item is ammo"));
        }
        Some(_) if !is_ammo => {
          loader.push_failure::<ItemDefinition>(
            name,
            "box_size",
            format!(
              "is for ammo alone, and the item is a '{}'",
              definition.r#type.get_name()
            ),
          );
        }
        _ => {}
      }
    }

    references.check_used(loader, &definitions);

    Self::new(references.key_by_entity(&definitions))
  }

  /// Returns the item of `entity`, or `None` for an entity that makes no inventory item.
  pub fn get(&self, entity: &EntityName) -> Option<&ItemDefinition> {
    self.items.get(entity)
  }

  /// Returns the type of every item, for the systems that ask nothing else of one.
  pub const fn get_types(&self) -> &ItemTypes {
    &self.types
  }

  /// Returns the ammo of a weapon of `entity`. The list is empty for anything else.
  pub fn get_ammo_classes(&self, entity: &EntityName) -> &[EntityName] {
    self.ammo_classes.get(entity).map_or(&[], Vec::as_slice)
  }

  /// Returns every item with its entity, in no particular order.
  pub fn iter(&self) -> impl Iterator<Item = (&EntityName, &ItemDefinition)> {
    self.items.iter()
  }

  /// Returns every sound the items' uses make. A sound named several times is repeated.
  pub fn list_sounds(&self) -> impl Iterator<Item = &str> {
    self
      .items
      .values()
      .filter_map(|item| item.usage.as_ref()?.sound.as_deref())
  }

  pub fn len(&self) -> usize {
    self.items.len()
  }

  pub fn is_empty(&self) -> bool {
    self.items.is_empty()
  }
}
