use std::sync::{Arc, LazyLock};

use xrf_collections::BTreeMap;
use xrf_game_attributes::{AttributeModifierDefinition, AttributeName, AttributeRegistry, ModifierOperation};
use xrf_game_contract::ItemType;
use xrf_game_contract::fixtures::sound_fixtures::sound;
use xrf_game_definition::{DefinitionKind, DefinitionReference, DefinitionReferenceMap, DefinitionValue};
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
use crate::place::item_place::ItemPlace;
use crate::scene::inventory_scene_mut::InventorySceneMut;
use crate::scene::inventory_world::InventoryWorld;
use crate::slot::slot_definition::SlotDefinition;
use crate::slot::slot_definitions::SlotDefinitions;
use crate::slot::slot_id::SlotId;
use crate::slot::slot_kind::SlotKind;
use crate::usage::item_usage::ItemUsage;
use crate::usage::item_uses::ItemUses;
use crate::worn::worn_share::WornShare;

/// Rifle for `PRIMARY_SLOT`, taken in hand.
pub(crate) const RIFLE: &str = "wpn_ak74";
/// Second rifle for the same slot.
pub(crate) const SECOND_RIFLE: &str = "wpn_abakan";
/// Outfit with room for two artefacts on the belt. It adds 10 kg for the actor and 5 kg for a stalker.
pub(crate) const OUTFIT: &str = "stalker_outfit";
/// Exoskeleton with a built-in helmet and no room for a backpack.
pub(crate) const CLOSED_OUTFIT: &str = "exo_outfit";
/// Helmet for its slot.
pub(crate) const HELMET: &str = "helm_respirator";
/// Backpack for its slot, adding 5 kg.
pub(crate) const BACKPACK: &str = "itm_backpack";
/// Artefact for the belt, adding 2 kg.
pub(crate) const ARTEFACT: &str = "af_medusa";
/// Box of 30 rounds that weighs 0.3 kg full, the rifle's first ammo.
pub(crate) const AMMO: &str = "ammo_5_45x39_fmj";
/// Second ammo of the rifle, in boxes of the same size.
pub(crate) const SECOND_AMMO: &str = "ammo_5_45x39_ap";
/// PDA for `WRIST_SLOT`, which stalkers do not have.
pub(crate) const PDA: &str = "device_pda";
/// Quest item of 9 kg that no owner can take.
pub(crate) const STATUE: &str = "quest_statue";
/// Bolt for its slot, taken in hand and kept there on a drop.
pub(crate) const BOLT: &str = "bolt";
/// Bread with two uses, removed once eaten.
pub(crate) const BREAD: &str = "bread";
/// Flask with one use, kept once drunk.
pub(crate) const FLASK: &str = "flask";

/// Model of the entity `RIFLE`.
pub(crate) const RIFLE_VISUAL: &str = "dynamics\\weapons\\wpn_ak74\\wpn_ak74";

/// Slot of a pistol.
pub(crate) const SIDEARM_SLOT: &str = "sidearm";
/// Slot of a rifle.
pub(crate) const PRIMARY_SLOT: &str = "primary";
/// Slot of the bolt, which a drop leaves in hand.
pub(crate) const BOLT_SLOT: &str = "bolt";
/// Slot of a PDA, which is never in hand and that only the player has.
pub(crate) const WRIST_SLOT: &str = "wrist";
/// Slot of an outfit, which the player alone has.
pub(crate) const OUTFIT_SLOT: &str = "outfit";
/// Slot of a helmet.
pub(crate) const HELMET_SLOT: &str = "helmet";
/// Slot of a backpack.
pub(crate) const BACKPACK_SLOT: &str = "backpack";
/// Slot of artefacts, with the places that the outfit grants.
pub(crate) const BELT_SLOT: &str = "belt";

/// Pouch of a bag, at hand while the bag is closed. No creature has it.
pub(crate) const POUCH_SLOT: &str = "pouch";
/// Slot of a gun for a scope, which the scope alone fits. No creature has it.
pub(crate) const SCOPE_MOUNT: &str = "scope_mount";
/// Slot of an armour plate, worn with the carrier it is in. No creature has it.
pub(crate) const PLATE_SLOT: &str = "plate";

/// Names a slot or an equip type as the definitions of a test do.
pub(crate) type Naming = fn(&str) -> String;

/// Returns the slot `name` of [`inventory`].
pub(crate) fn slot(name: &str) -> SlotId {
  slots(str::to_owned).find(name).expect("a slot of the tests")
}

/// Returns the place in the slot `name` of [`inventory`].
pub(crate) fn slot_place(name: &str) -> ItemPlace {
  ItemPlace::Slot(slot(name))
}

pub(crate) fn refer<K: DefinitionKind>(name: &str) -> Vec<DefinitionReference<K>> {
  vec![DefinitionReference::parse(name).expect("a name")]
}

/// Creates the slots of the tests, each filled by the one equip type it takes, which has its name.
fn slots(naming: Naming) -> SlotDefinitions {
  let create = |name: &str, order: u32| {
    let slot: SlotDefinition = SlotDefinition {
      order,
      takes: refer(&naming(name)),
      fills_from: refer(&naming(name)),
      is_drawn: false,
      is_kept_on_drop: false,
      is_refilled: false,
      is_quick_access: false,
      worn_share: None,
    };

    (naming(name), slot)
  };
  let draw = |(name, slot): (String, SlotDefinition)| (name, SlotDefinition { is_drawn: true, ..slot });
  let wear = |(name, slot): (String, SlotDefinition), share: WornShare| {
    (
      name,
      SlotDefinition {
        worn_share: Some(share),
        ..slot
      },
    )
  };
  let (bolt_name, bolt) = draw(create(BOLT_SLOT, 30));
  let (pouch_name, pouch) = create(POUCH_SLOT, 90);

  SlotDefinitions::new(BTreeMap::from([
    draw(create(SIDEARM_SLOT, 10)),
    draw(create(PRIMARY_SLOT, 20)),
    (
      bolt_name,
      SlotDefinition {
        is_kept_on_drop: true,
        ..bolt
      },
    ),
    create(WRIST_SLOT, 40),
    wear(create(OUTFIT_SLOT, 50), WornShare::Full),
    wear(create(HELMET_SLOT, 60), WornShare::Full),
    wear(create(BACKPACK_SLOT, 70), WornShare::Full),
    wear(create(BELT_SLOT, 80), WornShare::Condition),
    (
      pouch_name,
      SlotDefinition {
        is_quick_access: true,
        ..pouch
      },
    ),
    wear(create(PLATE_SLOT, 100), WornShare::Full),
    create(SCOPE_MOUNT, 200),
  ]))
}

pub(crate) fn items() -> Arc<ItemDefinitions> {
  items_named(str::to_owned)
}

fn items_named(naming: Naming) -> Arc<ItemDefinitions> {
  let slotted = |r#type: ItemType, slot: &str, weight: f32| ItemDefinition {
    weight,
    equip_types: refer(&naming(slot)),
    ..ItemDefinition::new(r#type)
  };

  let items: ItemDefinitions = ItemDefinitions::new(
    [
      (
        EntityName::new(RIFLE),
        ItemDefinition {
          visual: Some(String::from(RIFLE_VISUAL)),
          ..slotted(ItemType::Firearm, PRIMARY_SLOT, 3.0)
        },
      ),
      (
        EntityName::new(SECOND_RIFLE),
        slotted(ItemType::Firearm, PRIMARY_SLOT, 3.5),
      ),
      (
        EntityName::new(OUTFIT),
        ItemDefinition {
          gear: ItemGear {
            modifiers: vec![carry_weight(10.0)],
            ..ItemGear::default()
          },
          grants: BTreeMap::from([(naming(BELT_SLOT), 2)]).into(),
          ..slotted(ItemType::Outfit, OUTFIT_SLOT, 8.0)
        },
      ),
      (
        EntityName::new(CLOSED_OUTFIT),
        ItemDefinition {
          closes: [HELMET_SLOT, BACKPACK_SLOT]
            .iter()
            .flat_map(|slot| refer(&naming(slot)))
            .collect(),
          ..slotted(ItemType::Outfit, OUTFIT_SLOT, 20.0)
        },
      ),
      (EntityName::new(HELMET), slotted(ItemType::Helmet, HELMET_SLOT, 1.0)),
      (
        EntityName::new(BACKPACK),
        ItemDefinition {
          gear: ItemGear {
            modifiers: vec![carry_weight(5.0)],
            ..ItemGear::default()
          },
          ..slotted(ItemType::Outfit, BACKPACK_SLOT, 1.0)
        },
      ),
      (
        EntityName::new(ARTEFACT),
        ItemDefinition {
          gear: ItemGear {
            modifiers: vec![carry_weight(2.0)],
            ..ItemGear::default()
          },
          ..slotted(ItemType::Artefact, BELT_SLOT, 1.0)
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
      (EntityName::new(BOLT), slotted(ItemType::Bolt, BOLT_SLOT, 0.1)),
      (EntityName::new(PDA), slotted(ItemType::Miscellaneous, WRIST_SLOT, 0.1)),
      (
        EntityName::new(BREAD),
        ItemDefinition {
          weight: 0.3,
          usage: Some(ItemUsage {
            uses: ItemUses::Limited(2),
            is_removed_when_spent: true,
            sound: sound("inv_food"),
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

  /// Changes the definition of the item of `entity`. Weapons no longer know their ammo after it.
  pub(crate) fn edit_item(&mut self, entity: &str, edit: impl FnOnce(&mut ItemDefinition)) {
    let mut items: BTreeMap<EntityName, ItemDefinition> = self
      .items
      .iter()
      .map(|(entity, item)| (entity.clone(), item.clone()))
      .collect();

    edit(items.get_mut(&EntityName::new(entity)).expect("an item"));
    self.items = Arc::new(ItemDefinitions::new(items, &AttributeRegistry::default()));
  }

  /// Changes the definition of the slot `name`.
  pub(crate) fn edit_slot(&mut self, name: &str, edit: impl FnOnce(&mut SlotDefinition)) {
    let read: &SlotDefinitions = &self.config.slots;
    let mut slots: BTreeMap<String, SlotDefinition> = read
      .iter()
      .filter_map(|(id, slot)| Some((String::from(read.get_name(id)?), slot.clone())))
      .collect();

    edit(slots.get_mut(name).expect("a slot"));
    self.config.slots = Arc::new(SlotDefinitions::new(slots));
  }

  /// Gives the creatures of `entity` `places` in the slot `name`.
  pub(crate) fn set_places(&mut self, entity: &str, name: &str, places: u32) {
    let entity: EntityName = EntityName::new(entity);
    let mut changed: CreatureInventoryDefinition = self
      .config
      .creatures
      .get(&entity)
      .expect("the inventory of an entity")
      .clone();
    let mut slots: BTreeMap<String, u32> = changed
      .slots
      .iter()
      .map(|(slot, count)| (String::from(slot), *count))
      .collect();

    slots.insert(String::from(name), places);
    changed.slots = slots.into();
    self.config.creatures = Arc::new(CreatureInventories::new([(entity, Arc::new(changed))]));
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

/// Inventories of the player, stalkers and boars, which have no slot. A dog has none.
pub(crate) fn inventory() -> TestInventory {
  inventory_named(str::to_owned)
}

/// Creates [`inventory`] with every slot and equip type named by `naming`.
pub(crate) fn inventory_named(naming: Naming) -> TestInventory {
  let places = |slots: &[&str]| -> DefinitionReferenceMap<SlotKind, u32> {
    slots
      .iter()
      .map(|slot| (naming(slot), u32::from(*slot != BELT_SLOT)))
      .collect::<BTreeMap<String, u32>>()
      .into()
  };

  TestInventory {
    config: InventoryConfig {
      creatures: Arc::new(CreatureInventories::new([
        (
          EntityName::new("actor"),
          Arc::new(CreatureInventoryDefinition {
            max_weight: 35.0,
            is_weight_limited: false,
            is_auto_wield: true,
            slots: places(&[
              SIDEARM_SLOT,
              PRIMARY_SLOT,
              BOLT_SLOT,
              WRIST_SLOT,
              OUTFIT_SLOT,
              HELMET_SLOT,
              BACKPACK_SLOT,
              BELT_SLOT,
            ]),
          }),
        ),
        (
          EntityName::new("stalker"),
          Arc::new(CreatureInventoryDefinition {
            max_weight: 35.0,
            is_weight_limited: true,
            is_auto_wield: false,
            slots: places(&[SIDEARM_SLOT, PRIMARY_SLOT, BOLT_SLOT, HELMET_SLOT, BACKPACK_SLOT]),
          }),
        ),
        (
          EntityName::new("boar"),
          Arc::new(CreatureInventoryDefinition {
            max_weight: 35.0,
            is_weight_limited: true,
            is_auto_wield: false,
            slots: DefinitionReferenceMap::new(),
          }),
        ),
      ])),
      slots: Arc::new(slots(naming)),
      ..InventoryConfig::default()
    },
    items: items_named(naming),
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
