use std::sync::{Arc, LazyLock};

use xrf_game_objects::{ObjectId, ObjectRecord, ObjectRegistry, ObjectSwitching};
use xrf_spawn::ClsId;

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

/// A rifle: slot 3, taken in hand.
pub(crate) const RIFLE: &str = "wpn_ak74";
/// A second rifle for the same slot.
pub(crate) const SECOND_RIFLE: &str = "wpn_abakan";
/// An outfit letting the belt hold two artefacts, adding 10 kg for the actor and 5 kg for a stalker.
pub(crate) const OUTFIT: &str = "stalker_outfit";
/// An exoskeleton with a helmet of its own and no room for a backpack.
pub(crate) const CLOSED_OUTFIT: &str = "exo_outfit";
/// A helmet, slot 12.
pub(crate) const HELMET: &str = "helm_respirator";
/// A backpack, slot 13, adding 5 kg.
pub(crate) const BACKPACK: &str = "itm_backpack";
/// An artefact for the belt, adding 2 kg.
pub(crate) const ARTEFACT: &str = "af_medusa";
/// A box of 30 rounds weighing 0.3 kg full, the rifle's first ammo.
pub(crate) const AMMO: &str = "ammo_5.45x39_fmj";
/// The rifle's second ammo, of the same box.
pub(crate) const SECOND_AMMO: &str = "ammo_5.45x39_ap";
/// A PDA, which never goes in a stalker's slot.
pub(crate) const PDA: &str = "device_pda";
/// A 9 kg quest item no one can take.
pub(crate) const STATUE: &str = "quest_statue";
/// A bolt: slot 6, taken in hand and persistent.
pub(crate) const BOLT: &str = "bolt";
/// Bread of two uses, gone once eaten.
pub(crate) const BREAD: &str = "bread";
/// A flask of one use, kept once drunk.
pub(crate) const FLASK: &str = "flask";

/// The model `RIFLE`'s section names.
pub(crate) const RIFLE_VISUAL: &str = "dynamics\\weapons\\wpn_ak74\\wpn_ak74";

pub(crate) fn items() -> Arc<ItemDefinitions> {
  let slotted = |class: ClsId, slot: u8, weight: f32| ItemDefinition {
    weight,
    slot: Some(slot),
    is_ruck_default: false,
    ..ItemDefinition::new(class)
  };

  let items: ItemDefinitions = ItemDefinitions::new([
    (
      String::from(RIFLE),
      ItemDefinition {
        visual: Some(String::from(RIFLE_VISUAL)),
        ..slotted(ClsId::WpAk74, InventoryConfig::RIFLE_SLOT, 3.0)
      },
    ),
    (
      String::from(SECOND_RIFLE),
      slotted(ClsId::WpAk74, InventoryConfig::RIFLE_SLOT, 3.5),
    ),
    (
      String::from(OUTFIT),
      ItemDefinition {
        gear: ItemGear {
          belt_width: 2,
          carry_weight: 10.0,
          npc_carry_weight: 5.0,
          ..ItemGear::default()
        },
        ..slotted(ClsId::EStlk, InventoryConfig::OUTFIT_SLOT, 8.0)
      },
    ),
    (
      String::from(CLOSED_OUTFIT),
      ItemDefinition {
        gear: ItemGear {
          is_helmet_allowed: false,
          is_backpack_allowed: false,
          ..ItemGear::default()
        },
        ..slotted(ClsId::EStlk, InventoryConfig::OUTFIT_SLOT, 20.0)
      },
    ),
    (
      String::from(HELMET),
      slotted(ClsId::EHlmet, InventoryConfig::HELMET_SLOT, 1.0),
    ),
    (
      String::from(BACKPACK),
      ItemDefinition {
        gear: ItemGear {
          carry_weight: 5.0,
          ..ItemGear::default()
        },
        ..slotted(ClsId::EStlk, InventoryConfig::BACKPACK_SLOT, 1.0)
      },
    ),
    (
      String::from(ARTEFACT),
      ItemDefinition {
        weight: 1.0,
        is_belt: true,
        is_ruck_default: false,
        gear: ItemGear {
          carry_weight: 2.0,
          ..ItemGear::default()
        },
        ..ItemDefinition::new(ClsId::Artefact)
      },
    ),
    (
      String::from(AMMO),
      ItemDefinition {
        weight: 0.3,
        box_size: Some(30),
        ..ItemDefinition::new(ClsId::AmmoS)
      },
    ),
    (
      String::from(SECOND_AMMO),
      ItemDefinition {
        weight: 0.3,
        box_size: Some(30),
        ..ItemDefinition::new(ClsId::AmmoS)
      },
    ),
    (
      String::from(BOLT),
      slotted(ClsId::IIBolt, InventoryConfig::BOLT_SLOT, 0.1),
    ),
    (String::from(PDA), slotted(ClsId::DPda, InventoryConfig::PDA_SLOT, 0.1)),
    (
      String::from(BREAD),
      ItemDefinition {
        weight: 0.3,
        usage: Some(ItemUsage {
          uses: ItemUses::Limited(2),
          is_removed_when_spent: true,
          sound: Some(String::from("interface\\inv_food")),
          effects: Vec::new(),
        }),
        ..ItemDefinition::new(ClsId::SFood)
      },
    ),
    (
      String::from(FLASK),
      ItemDefinition {
        weight: 0.5,
        usage: Some(ItemUsage {
          uses: ItemUses::Limited(1),
          is_removed_when_spent: false,
          sound: None,
          effects: Vec::new(),
        }),
        ..ItemDefinition::new(ClsId::SFood)
      },
    ),
    (
      String::from(STATUE),
      ItemDefinition {
        weight: 9.0,
        can_take: false,
        is_quest: true,
        ..ItemDefinition::new(ClsId::WpAk74)
      },
    ),
  ]);

  Arc::new(items.with_ammo_classes(RIFLE, vec![String::from(AMMO), String::from(SECOND_AMMO)]))
}

/// The inventory's rows with the configs they read, as the game keeps them in its stores and static data.
pub(crate) struct TestInventory {
  pub config: InventoryConfig,
  pub items: Arc<ItemDefinitions>,
  pub stores: InventoryStores,
}

impl TestInventory {
  /// A read of the rows.
  pub(crate) fn get(&self) -> Inventory<'_> {
    Inventory {
      config: &self.config,
      items: &self.items,
      stores: &self.stores,
    }
  }

  /// A change of the rows at tick 0.
  pub(crate) fn edit(&mut self) -> InventoryMut<'_> {
    InventoryMut {
      config: &self.config,
      items: &self.items,
      stores: &mut self.stores,
      tick: 0,
    }
  }
}

pub(crate) fn inventory() -> TestInventory {
  TestInventory {
    config: InventoryConfig::default(),
    items: items(),
    stores: InventoryStores::default(),
  }
}

pub(crate) fn record(section: &str, class: ClsId) -> ObjectRecord {
  ObjectRecord {
    section: String::from(section),
    name: String::from(section),
    class,
    position: Default::default(),
    direction: Default::default(),
    game_vertex: Some(0),
    level_vertex: Some(0),
    story_id: None,
    spawn_id: ObjectRecord::NO_SPAWN_ID,
    switching: ObjectSwitching::ByDistance,
  }
}

/// Creates an object of `section` and `class` on level 0.
pub(crate) fn create(registry: &mut ObjectRegistry, section: &str, class: ClsId) -> ObjectId {
  registry.create(record(section, class), Some(0)).expect("created")
}

/// Creates the actor, online as an owner acting in play is.
pub(crate) fn actor(registry: &mut ObjectRegistry) -> ObjectId {
  let owner: ObjectId = create(registry, "actor", ClsId::SActor);

  online(registry, owner)
}

/// Creates a stalker, online as an owner acting in play is.
pub(crate) fn stalker(registry: &mut ObjectRegistry) -> ObjectId {
  let owner: ObjectId = create(registry, "stalker", ClsId::AiStlS);

  online(registry, owner)
}

/// Brings `owner` online at the first tick, returning it.
fn online(registry: &mut ObjectRegistry, owner: ObjectId) -> ObjectId {
  registry.bring_online(owner, 0);

  owner
}

/// Creates an item of `section` as its class in [`items`].
pub(crate) fn item(registry: &mut ObjectRegistry, section: &str) -> ObjectId {
  let class: ClsId = items().get_class(section).expect("an item section").clone();

  create(registry, section, class)
}

/// The hooks as the game starts them, letting every use and search go ahead.
pub(crate) static HOOKS: LazyLock<InventoryHooks> = LazyLock::new(InventoryHooks::default);

/// A command's scene over `registry` and `world`, with the default hooks.
pub(crate) fn scene<'a>(registry: &'a mut ObjectRegistry, world: &'a dyn InventoryWorld) -> InventorySceneMut<'a> {
  InventorySceneMut {
    registry,
    world,
    hooks: &HOOKS,
  }
}
