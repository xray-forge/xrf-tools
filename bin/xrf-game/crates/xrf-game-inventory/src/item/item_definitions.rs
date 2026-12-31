use std::sync::Arc;

use serde::Serialize;
use xrf_collections::{BTreeMap, HashMap};
use xrf_game_attributes::{AttributeModifier, AttributeRegistry};
use xrf_game_contract::{EntityReferences, ItemKind, ItemType, ItemTypes};
use xrf_game_definition::{DefinitionChoice, DefinitionLoader, DefinitionReference};
use xrf_game_objects::EntityName;

use crate::item::item_appearance::ItemAppearance;
use crate::item::item_definition::ItemDefinition;
use crate::item::item_gear::ItemGear;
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
  /// Look of each item with nothing fitted to it and no round loaded, for those whose model can hide anything or hold
  /// others.
  #[serde(skip)]
  bare_appearances: HashMap<EntityName, Arc<ItemAppearance>>,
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
      bare_appearances: items
        .iter()
        .filter(|(_, item)| !item.hidden_nodes.is_empty() || !item.loaded_nodes.is_empty() || !item.mounts.is_empty())
        .map(|(entity, item)| {
          let appearance: ItemAppearance = ItemAppearance {
            hidden_nodes: item.list_hidden_nodes(false, |_| false),
            attachments: Vec::new(),
          };

          (entity.clone(), Arc::new(appearance))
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
  /// that `attributes` lacks or no system reads modifiers of. So is an item that closes or grants a slot it is worn in,
  /// and an item that shows a slot of which it has no place, or one twice. Warnings are an equip type that none of
  /// `slots` takes, a slot inside an item that no item fits, an item that would do something worn and is worn in none,
  /// and one that closes the slot of an item it can be worn inside. These checks of slots wait for definitions without
  /// a failure, as the slot may be among those refused.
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

        Self::check_worn(loader, name, definition, slots);
        Self::check_inside(loader, name, definition, &definitions, slots);
      }

      Self::check_mounts(loader, name, definition);

      for (index, modifier) in definition.gear.modifiers.iter().enumerate() {
        if let Err(message) = attributes.resolve_modifier(modifier) {
          loader.push_failure::<ItemDefinition>(name, &format!("gear.modifiers.{}.attribute", index + 1), message);
        }
      }
    }

    references.check_used(loader, &definitions);

    Self::new(references.key_by_entity(&definitions), attributes)
  }

  /// Reports what `definition` does while worn and can not: closing a slot it is worn in or granting places there, and
  /// anything at all when it is worn in none.
  fn check_worn(loader: &mut DefinitionLoader, name: &str, definition: &ItemDefinition, slots: &SlotDefinitions) {
    let ItemGear { modifiers, power_loss } = &definition.gear;
    let is_idle: bool =
      definition.grants.is_empty() && definition.closes.is_empty() && modifiers.is_empty() && power_loss.is_none();

    if !is_idle && !slots.is_wearable(definition) {
      loader.push_warning::<ItemDefinition>(
        name,
        "has `gear`, `grants` or `closes` and is worn in no slot, so they do nothing",
      );
    }

    for (id, _) in slots.iter_worn(definition) {
      let Some(slot) = slots.get_name(id) else {
        continue;
      };

      if definition.closes.iter().any(|closed| closed.get_name() == slot) {
        loader.push_failure::<ItemDefinition>(name, "closes", format!("names '{slot}', which the item is worn in"));
      }

      if definition.grants.get(slot).is_some() {
        loader.push_failure::<ItemDefinition>(
          name,
          &format!("grants.{slot}"),
          "makes room where the item itself is worn",
        );
      }
    }
  }

  /// Reports each mount of `definition` for a slot of which it has no place, and each other one for the same slot.
  fn check_mounts(loader: &mut DefinitionLoader, name: &str, definition: &ItemDefinition) {
    for (index, mount) in definition.mounts.iter().enumerate() {
      let slot: &str = mount.slot.get_name();
      let message: &str = if definition.slots.get(slot).is_none() {
        "of which the item has no place in `slots`"
      } else if definition.mounts[..index].iter().any(|other| other.slot == mount.slot) {
        "which another mount shows"
      } else {
        continue;
      };

      loader.push_failure::<ItemDefinition>(
        name,
        &format!("mounts.{}.slot", index + 1),
        format!("names '{slot}', {message}"),
      );
    }
  }

  /// Reports what `holder` can not do with its own slots: hold any of `definitions` in one, or stay worn with one that
  /// closes the slot it is worn in.
  fn check_inside(
    loader: &mut DefinitionLoader,
    name: &str,
    holder: &ItemDefinition,
    definitions: &BTreeMap<String, ItemDefinition>,
    slots: &SlotDefinitions,
  ) {
    for (inner_name, inner) in holder
      .slots
      .iter()
      .filter_map(|(slot, _)| Some((slot, slots.get(slots.find(slot)?)?)))
    {
      let mut is_fitted: bool = false;

      for (item, definition) in definitions.iter().filter(|(_, item)| inner.is_taking(item)) {
        is_fitted = true;

        let closed = slots
          .iter_worn(holder)
          .filter_map(|(id, _)| slots.get_name(id))
          .filter(|_| inner.worn_share.is_some())
          .find(|slot| definition.closes.iter().any(|closed| closed.get_name() == *slot));

        if let Some(slot) = closed {
          loader.push_warning::<ItemDefinition>(
            item,
            format!("closes '{slot}', so its wearer takes off '{name}' as soon as it is in there"),
          );
        }
      }

      if !is_fitted {
        loader.push_warning::<ItemDefinition>(name, format!("has the slot '{inner_name}', which no item fits"));
      }
    }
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

  /// Returns whether the model of an item of `entity` shows what is in its slots, or hides a part of itself.
  pub fn has_appearance(&self, entity: &EntityName) -> bool {
    self.bare_appearances.contains_key(entity)
  }

  /// Returns the look of an item of `entity` with nothing fitted to it and no round loaded, or `None` for one whose
  /// model always looks the same.
  pub(crate) fn get_bare_appearance(&self, entity: &EntityName) -> Option<&Arc<ItemAppearance>> {
    self.bare_appearances.get(entity)
  }

  /// Returns the ammo of a weapon of `entity`. The list is empty for anything else.
  pub fn get_ammo_classes(&self, entity: &EntityName) -> &[EntityName] {
    self.ammo_classes.get(entity).map_or(&[], Vec::as_slice)
  }

  /// Returns every item with its entity, in no particular order.
  pub fn iter(&self) -> impl Iterator<Item = (&EntityName, &ItemDefinition)> {
    self.items.iter()
  }

  /// Returns the name of every sound the items' uses make. A sound named several times is repeated.
  pub fn list_sounds(&self) -> impl Iterator<Item = &str> {
    self
      .items
      .values()
      .filter_map(|item| item.usage.as_ref()?.sound.as_ref())
      .map(DefinitionReference::get_name)
  }

  pub fn len(&self) -> usize {
    self.items.len()
  }

  pub fn is_empty(&self) -> bool {
    self.items.is_empty()
  }
}
