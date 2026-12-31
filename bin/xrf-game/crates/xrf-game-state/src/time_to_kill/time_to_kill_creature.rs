use xrf_error::{XrfError, XrfResult};
use xrf_game_attributes::{AttributeSource, AttributeSources};
use xrf_game_contract::Hit;
use xrf_game_health::{CreatureEquipment, CreatureHarm, Health, HealthConfigs, HealthStores};
use xrf_game_inventory::{Inventory, InventoryConfig, InventoryMut, InventoryRefusal, InventoryStores, ItemPlace};
use xrf_game_objects::{EntityName, ObjectCreature, ObjectId, ObjectPlace, ObjectRegistry, ObjectVisual};
use xrf_game_weapons::{AmmoDefinition, ShotSetup, ShotValues, WeaponConfig, WeaponModifiers};
use xrf_math::glam::Vec3;

use crate::hit::game_creature_equipment::GameCreatureEquipment;
use crate::spawn::game_definitions::GameDefinitions;
use crate::time_to_kill::time_to_kill_bullet::TimeToKillBullet;

/// Creature that shoots or is shot, unhurt and dressed as asked, in a world of its own.
///
/// The game's own systems make, dress and hit it, so nothing here knows how armour or a gun works.
pub(crate) struct TimeToKillCreature<'a> {
  definitions: &'a GameDefinitions,
  health: &'a HealthConfigs,
  inventory: &'a InventoryConfig,
  objects: ObjectRegistry,
  stores: InventoryStores,
  hurt: HealthStores,
  id: ObjectId,
}

impl<'a> TimeToKillCreature<'a> {
  /// Creates a creature of `entity` with the clothes of `visual`, which wears each item of `worn`.
  ///
  /// # Errors
  ///
  /// Returns an error for an entity that takes no hits, and for an item that it cannot wear, or not beside the others.
  pub(crate) fn create(
    definitions: &'a GameDefinitions,
    health: &'a HealthConfigs,
    inventory: &'a InventoryConfig,
    entity: &EntityName,
    visual: Option<&ObjectVisual>,
    worn: &[EntityName],
  ) -> XrfResult<Self> {
    let place: ObjectPlace = ObjectPlace {
      position: Vec3::ZERO,
      direction: Vec3::ZERO,
      level: None,
      game_vertex: None,
    };
    let mut objects: ObjectRegistry = ObjectRegistry::default();
    let id: ObjectId = objects
      .create_in_play(entity, place)
      .ok_or_else(|| XrfError::invalid("a new world has no free id"))?;

    objects.set_creature(
      id,
      ObjectCreature {
        health: Health::MAX_HEALTH,
      },
    );
    objects.bring_online(id, 0);

    if let Some(visual) = visual {
      objects.set_visual(id, visual.clone());
    }

    let mut target: Self = Self {
      definitions,
      health,
      inventory,
      objects,
      stores: InventoryStores::default(),
      hurt: HealthStores::default(),
      id,
    };

    if target
      .get_health()
      .get_damage_model(id, &target.objects, &target.get_equipment())
      .is_none()
    {
      return Err(XrfError::invalid(format!("'{entity}' is no creature that takes hits")));
    }

    let items: Vec<ObjectId> = worn
      .iter()
      .map(|item| {
        target
          .put_on(item)
          .map_err(|refusal| XrfError::invalid(format!("'{entity}' cannot wear '{item}': {refusal}")))
      })
      .collect::<XrfResult<_>>()?;
    let is_worn: Vec<ObjectId> = target.get_equipment().list_worn(&target.objects, id);

    // One item may take the place of another.
    if let Some((_, item)) = items.iter().zip(worn).find(|(id, _)| !is_worn.contains(id)) {
      return Err(XrfError::invalid(format!(
        "'{entity}' cannot wear '{item}' beside the rest of its gear"
      )));
    }

    Ok(target)
  }

  /// Gives an item of `entity` to the creature, and puts it on unless it does so by itself.
  ///
  /// # Errors
  ///
  /// Returns the refusal of the inventory, and that of a slot where none that is worn takes the item.
  fn put_on(&mut self, entity: &EntityName) -> Result<ObjectId, InventoryRefusal> {
    let mut inventory: InventoryMut<'_> = InventoryMut {
      config: self.inventory,
      items: &self.definitions.items,
      stores: &mut self.stores,
      tick: 0,
    };
    let item: ObjectId = inventory.give(&mut self.objects, self.id, entity)?;
    let is_worn: bool = inventory
      .get()
      .list_worn(&self.objects, self.id)
      .iter()
      .any(|worn| worn.item == item);
    let is_put_on: bool = is_worn
      || self
        .inventory
        .slots
        .iter()
        .filter(|(_, slot)| slot.worn_share.is_some())
        .any(|(slot, _)| {
          inventory
            .move_to(&mut self.objects, self.id, item, ItemPlace::Slot(slot))
            .is_ok()
        });

    if is_put_on {
      Ok(item)
    } else {
      Err(InventoryRefusal::SlotRefused)
    }
  }

  /// Returns the number of hits by `bullet` on `bone` that kill it, each weighed alike; `None` where they never do.
  pub(crate) fn count_hits(&self, bullet: &TimeToKillBullet, bone: Option<&str>) -> Option<u32> {
    let inventory: Inventory<'_> = self.get_inventory();
    let worn: [&dyn AttributeSource; 1] = [&inventory];
    let sources: AttributeSources<'_> = AttributeSources::new(&self.definitions.attributes, &worn);

    let harm: CreatureHarm = self.get_health().preview(
      &Hit {
        target: self.id,
        owner: self.id,
        weapon: None,
        bone: bone.map(String::from),
        damage_type: bullet.damage_type,
        power: bullet.power,
        armor_piercing: bullet.armor_piercing,
        direction: Vec3::ZERO,
        impulse: 0.0,
      },
      &self.objects,
      &self.get_equipment(),
      &sources.read(&self.objects, self.id, None),
    )?;

    harm.count_hits(Health::MAX_HEALTH)
  }

  /// Weighs a shot from the hip that it fires with the gun of `config`, new and with nothing fitted, and `ammo`.
  pub(crate) fn weigh_shot(&self, config: &WeaponConfig, ammo: &AmmoDefinition) -> ShotValues {
    ShotValues::weigh(
      &WeaponModifiers {
        registry: &self.definitions.attributes,
        objects: &self.objects,
        worn: &self.get_inventory(),
        fitted_item: None,
        holder: self.id,
        holder_row: None,
      },
      config,
      ammo,
      &ShotSetup {
        condition: 1.0,
        holder_dispersion: 0.0,
        damage_dealt: 1.0,
        is_aiming: false,
      },
    )
  }

  fn get_health(&self) -> Health<'_> {
    Health::new(self.health, None, &self.hurt)
  }

  fn get_equipment(&self) -> GameCreatureEquipment<'_> {
    GameCreatureEquipment::of_inventory(self.get_inventory())
  }

  fn get_inventory(&self) -> Inventory<'_> {
    Inventory {
      config: self.inventory,
      items: &self.definitions.items,
      stores: &self.stores,
    }
  }
}
