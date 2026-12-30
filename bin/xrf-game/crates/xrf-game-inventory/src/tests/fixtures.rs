use std::sync::{Arc, LazyLock};

use xrf_game_attributes::{AttributeModifierDefinition, AttributeName, AttributeRegistry, ModifierOperation};
use xrf_game_contract::ItemType;
use xrf_game_definition::DefinitionReferenceMap;
use xrf_game_graph::{GraphVertexId, LevelId};
use xrf_game_objects::{EntityName, ObjectId, ObjectRecord, ObjectRegistry, ObjectSwitching};

use crate::creature::creature_inventories::CreatureInventories;
use crate::creature::creature_inventory_definition::CreatureInventoryDefinition;
use crate::hooks::inventory_hooks::InventoryHooks;
use crate::inventory::inventory::Inventory;
use crate::inventory::inventory_config::InventoryConfig;
use crate::inventory::inventory_mut::InventoryMut;
use crate::inventory::inventory_stores::InventoryStores;
use crate::item::item_definition::ItemDefinition;
use crate::item::item_definitions::ItemDefinitions;
use crate::item::item_gear::ItemGear;
use crate::item::item_usage::ItemUsage;
use crate::item::item_uses::ItemUses;
use crate::scene::inventory_scene_mut::InventorySceneMut;
use crate::scene::inventory_world::InventoryWorld;

/// Rifle for slot 3, taken in hand.
pub(crate) const RIFLE: &str = "wpn_ak74";
/// Second rifle for the same slot.
pub(crate) const SECOND_RIFLE: &str = "wpn_abakan";
/// Outfit with room for two artefacts on the belt. It adds 10 kg for the actor and 5 kg for a stalker.
pub(crate) const OUTFIT: &str = "stalker_outfit";
/// Exoskeleton with a built-in helmet and no room for a backpack.
pub(crate) const CLOSED_OUTFIT: &str = "exo_outfit";
/// Helmet for slot 12.
pub(crate) const HELMET: &str = "helm_respirator";
/// Backpack for slot 13, adding 5 kg.
pub(crate) const BACKPACK: &str = "itm_backpack";
/// Artefact for the belt, adding 2 kg.
pub(crate) const ARTEFACT: &str = "af_medusa";
/// Box of 30 rounds that weighs 0.3 kg full, the rifle's first ammo.
pub(crate) const AMMO: &str = "ammo_5_45x39_fmj";
/// Second ammo of the rifle, in boxes of the same size.
pub(crate) const SECOND_AMMO: &str = "ammo_5_45x39_ap";
/// PDA, which never goes in a stalker's slot.
pub(crate) const PDA: &str = "device_pda";
/// Quest item of 9 kg that no owner can take.
pub(crate) const STATUE: &str = "quest_statue";
/// Bolt for slot 6, taken in hand and persistent.
pub(crate) const BOLT: &str = "bolt";
/// Bread with two uses, removed once eaten.
pub(crate) const BREAD: &str = "bread";
/// Flask with one use, kept once drunk.
pub(crate) const FLASK: &str = "flask";

/// Model of the entity `RIFLE`.
pub(crate) const RIFLE_VISUAL: &str = "dynamics\\weapons\\wpn_ak74\\wpn_ak74";

pub(crate) fn items() -> Arc<ItemDefinitions> {
  let slotted = |r#type: ItemType, slot: u8, weight: f32| ItemDefinition {
    weight,
    slot: Some(slot),
    is_ruck_default: false,
    ..ItemDefinition::new(r#type)
  };

  let items: ItemDefinitions = ItemDefinitions::new(
    [
      (
        EntityName::new(RIFLE),
        ItemDefinition {
          visual: Some(String::from(RIFLE_VISUAL)),
          ..slotted(ItemType::Firearm, InventoryConfig::RIFLE_SLOT, 3.0)
        },
      ),
      (
        EntityName::new(SECOND_RIFLE),
        slotted(ItemType::Firearm, InventoryConfig::RIFLE_SLOT, 3.5),
      ),
      (
        EntityName::new(OUTFIT),
        ItemDefinition {
          gear: ItemGear {
            belt_width: 2,
            modifiers: vec![carry_weight(10.0)],
            ..ItemGear::default()
          },
          ..slotted(ItemType::Outfit, InventoryConfig::OUTFIT_SLOT, 8.0)
        },
      ),
      (
        EntityName::new(CLOSED_OUTFIT),
        ItemDefinition {
          gear: ItemGear {
            is_helmet_allowed: false,
            is_backpack_allowed: false,
            ..ItemGear::default()
          },
          ..slotted(ItemType::Outfit, InventoryConfig::OUTFIT_SLOT, 20.0)
        },
      ),
      (
        EntityName::new(HELMET),
        slotted(ItemType::Helmet, InventoryConfig::HELMET_SLOT, 1.0),
      ),
      (
        EntityName::new(BACKPACK),
        ItemDefinition {
          gear: ItemGear {
            modifiers: vec![carry_weight(5.0)],
            ..ItemGear::default()
          },
          ..slotted(ItemType::Outfit, InventoryConfig::BACKPACK_SLOT, 1.0)
        },
      ),
      (
        EntityName::new(ARTEFACT),
        ItemDefinition {
          weight: 1.0,
          is_belt: true,
          is_ruck_default: false,
          gear: ItemGear {
            modifiers: vec![carry_weight(2.0)],
            ..ItemGear::default()
          },
          ..ItemDefinition::new(ItemType::Artefact)
        },
      ),
      (
        EntityName::new(AMMO),
        ItemDefinition {
          weight: 0.3,
          box_size: Some(30),
          ..ItemDefinition::new(ItemType::Ammo)
        },
      ),
      (
        EntityName::new(SECOND_AMMO),
        ItemDefinition {
          weight: 0.3,
          box_size: Some(30),
          ..ItemDefinition::new(ItemType::Ammo)
        },
      ),
      (
        EntityName::new(BOLT),
        slotted(ItemType::Bolt, InventoryConfig::BOLT_SLOT, 0.1),
      ),
      (
        EntityName::new(PDA),
        slotted(ItemType::Miscellaneous, InventoryConfig::PDA_SLOT, 0.1),
      ),
      (
        EntityName::new(BREAD),
        ItemDefinition {
          weight: 0.3,
          usage: Some(ItemUsage {
            uses: ItemUses::Limited(2),
            is_removed_when_spent: true,
            sound: Some(String::from("interface\\inv_food")),
            effects: Vec::new(),
          }),
          ..ItemDefinition::new(ItemType::Consumable)
        },
      ),
      (
        EntityName::new(FLASK),
        ItemDefinition {
          weight: 0.5,
          usage: Some(ItemUsage {
            uses: ItemUses::Limited(1),
            is_removed_when_spent: false,
            sound: None,
            effects: Vec::new(),
          }),
          ..ItemDefinition::new(ItemType::Consumable)
        },
      ),
      (
        EntityName::new(STATUE),
        ItemDefinition {
          weight: 9.0,
          can_take: false,
          is_quest: true,
          ..ItemDefinition::new(ItemType::Firearm)
        },
      ),
    ],
    &AttributeRegistry::default(),
  );

  Arc::new(items.with_ammo_classes(
    &EntityName::new(RIFLE),
    vec![EntityName::new(AMMO), EntityName::new(SECOND_AMMO)],
  ))
}

/// Creates a modifier that adds `kilograms` to what a creature may carry.
fn carry_weight(kilograms: f32) -> AttributeModifierDefinition {
  AttributeModifierDefinition {
    attribute: AttributeName::new("carry_weight"),
    operation: ModifierOperation::Add,
    magnitude: kilograms,
  }
}

/// Rows of the inventory with the configs they need.
pub(crate) struct TestInventory {
  pub config: InventoryConfig,
  pub items: Arc<ItemDefinitions>,
  pub stores: InventoryStores,
}

impl TestInventory {
  /// Returns read access to the rows.
  pub(crate) fn get(&self) -> Inventory<'_> {
    Inventory {
      config: &self.config,
      items: &self.items,
      stores: &self.stores,
    }
  }

  /// Returns a change of the rows at tick 0.
  pub(crate) fn edit(&mut self) -> InventoryMut<'_> {
    InventoryMut {
      config: &self.config,
      items: &self.items,
      stores: &mut self.stores,
      tick: 0,
    }
  }
}

/// Inventories of the player, stalkers and boars. A dog has none.
pub(crate) fn inventory() -> TestInventory {
  TestInventory {
    config: InventoryConfig {
      creatures: Arc::new(CreatureInventories::new([
        (
          EntityName::new("actor"),
          Arc::new(CreatureInventoryDefinition {
            max_weight: 35.0,
            is_weight_limited: false,
            has_belt: true,
            is_auto_wield: true,
            refused_slots: Vec::new(),
            slots: DefinitionReferenceMap::new(),
          }),
        ),
        (
          EntityName::new("stalker"),
          Arc::new(CreatureInventoryDefinition {
            max_weight: 35.0,
            is_weight_limited: true,
            has_belt: false,
            is_auto_wield: false,
            refused_slots: vec![InventoryConfig::OUTFIT_SLOT, InventoryConfig::PDA_SLOT],
            slots: DefinitionReferenceMap::new(),
          }),
        ),
        (
          EntityName::new("boar"),
          Arc::new(CreatureInventoryDefinition {
            max_weight: 35.0,
            is_weight_limited: true,
            has_belt: false,
            is_auto_wield: false,
            refused_slots: Vec::new(),
            slots: DefinitionReferenceMap::new(),
          }),
        ),
      ])),
      ..InventoryConfig::default()
    },
    items: items(),
    stores: InventoryStores::default(),
  }
}

pub(crate) fn record(entity: &str) -> ObjectRecord {
  ObjectRecord {
    entity: EntityName::new(entity),
    name: String::from(entity),
    position: Default::default(),
    direction: Default::default(),
    game_vertex: Some(GraphVertexId::of_index(0)),
    placement: None,
    story_id: None,
    switching: ObjectSwitching::ByDistance,
    is_level_scoped: false,
  }
}

/// Creates an object of `entity` and `class` on level 0.
pub(crate) fn create(registry: &mut ObjectRegistry, entity: &str) -> ObjectId {
  registry
    .create(record(entity), Some(LevelId::new(0, "shore")))
    .expect("created")
}

/// Creates an online actor.
pub(crate) fn actor(registry: &mut ObjectRegistry) -> ObjectId {
  let owner: ObjectId = create(registry, "actor");

  online(registry, owner)
}

/// Creates an online stalker.
pub(crate) fn stalker(registry: &mut ObjectRegistry) -> ObjectId {
  let owner: ObjectId = create(registry, "stalker");

  online(registry, owner)
}

/// Brings `owner` online at the first tick and returns it.
fn online(registry: &mut ObjectRegistry, owner: ObjectId) -> ObjectId {
  registry.bring_online(owner, 0);

  owner
}

/// Creates an item of `entity`, one of [`items`].
pub(crate) fn item(registry: &mut ObjectRegistry, entity: &str) -> ObjectId {
  assert!(items().get(&EntityName::new(entity)).is_some(), "'{entity}' is an item");

  create(registry, entity)
}

/// Default hooks, which allow every use and search.
pub(crate) static HOOKS: LazyLock<InventoryHooks> = LazyLock::new(InventoryHooks::default);

/// Returns a command's scene over `registry` and `world` with the default hooks.
pub(crate) fn scene<'a>(registry: &'a mut ObjectRegistry, world: &'a dyn InventoryWorld) -> InventorySceneMut<'a> {
  InventorySceneMut {
    registry,
    world,
    hooks: &HOOKS,
  }
}
