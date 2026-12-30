use serde::Serialize;
use xrf_collections::{BTreeMap, HashMap};
use xrf_game_attributes::{AttributeModifier, AttributeRegistry};
use xrf_game_contract::{EntityReferences, ItemKind, ItemType, ItemTypes};
use xrf_game_definition::{DefinitionChoice, DefinitionLoader, DefinitionReference};
use xrf_game_objects::EntityName;

use crate::item::item_definition::ItemDefinition;
use crate::slot::slot_definitions::SlotDefinitions;

/// Items of a game by entity, read once with its definitions. Spawns, supplies and the ammo of a weapon name items by
/// entity.
#[derive(Clone, Debug, Default, Serialize)]
pub struct ItemDefinitions {
  items: HashMap<EntityName, ItemDefinition>,
  /// Type of each item, for the systems that ask nothing else of one.
  #[serde(skip)]
  types: ItemTypes,
  /// Modifiers of each item that has any on its wearer, with the attributes found.
  #[serde(skip)]
  worn_modifiers: HashMap<EntityName, Vec<AttributeModifier>>,
  /// Ammo of each weapon. A new weapon takes the first.
  ammo_classes: HashMap<EntityName, Vec<EntityName>>,
}

impl ItemDefinitions {
  /// Creates a table of `items` by entity, without ammo for any weapon. `attributes` are those that the items may
  /// modify, and a modifier of any other is left out.
  pub fn new(items: impl IntoIterator<Item = (EntityName, ItemDefinition)>, attributes: &AttributeRegistry) -> Self {
    let items: HashMap<EntityName, ItemDefinition> = items.into_iter().collect();

    Self {
      types: ItemTypes::new(items.iter().map(|(entity, item)| (entity.clone(), item.r#type))),
      worn_modifiers: items
        .iter()
        .filter(|(_, item)| !item.gear.modifiers.is_empty())
        .map(|(entity, item)| {
          let modifiers: Vec<AttributeModifier> = item
            .gear
            .modifiers
            .iter()
            .filter_map(|modifier| attributes.resolve_modifier(modifier).ok())
            .collect();

          (entity.clone(), modifiers)
        })
        .collect(),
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
  /// Reports a failure for an ammo box without a size, for a size on anything else, and for a modifier of an attribute
  /// that `attributes` lacks or no system reads modifiers of. An equip type that none of `slots` takes is a warning,
  /// unless a failure was found, as the slot may be among those refused.
  pub fn read(
    loader: &mut DefinitionLoader,
    references: &EntityReferences<ItemKind>,
    attributes: &AttributeRegistry,
    slots: &SlotDefinitions,
  ) -> Self {
    let definitions: BTreeMap<String, ItemDefinition> = loader.read::<ItemDefinition>();
    let are_slots_whole: bool = !loader.has_failures();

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

      if are_slots_whole {
        let unused = definition
          .equip_types
          .iter()
          .map(DefinitionReference::get_name)
          .filter(|equip_type| !slots.is_taken(equip_type));

        for equip_type in unused {
          loader
            .push_warning::<ItemDefinition>(name, format!("has the equip type '{equip_type}', which no slot takes"));
        }
      }

      for (index, modifier) in definition.gear.modifiers.iter().enumerate() {
        if let Err(message) = attributes.resolve_modifier(modifier) {
          loader.push_failure::<ItemDefinition>(name, &format!("gear.modifiers.{}.attribute", index + 1), message);
        }
      }
    }

    references.check_used(loader, &definitions);

    Self::new(references.key_by_entity(&definitions), attributes)
  }

  /// Returns the item of `entity`, or `None` for an entity that makes no inventory item.
  pub fn get(&self, entity: &EntityName) -> Option<&ItemDefinition> {
    self.items.get(entity)
  }

  /// Returns the type of every item, for the systems that ask nothing else of one.
  pub const fn get_types(&self) -> &ItemTypes {
    &self.types
  }

  /// Returns the modifiers that an item of `entity` has on its wearer.
  pub fn get_worn_modifiers(&self, entity: &EntityName) -> &[AttributeModifier] {
    self.worn_modifiers.get(entity).map_or(&[], Vec::as_slice)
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
