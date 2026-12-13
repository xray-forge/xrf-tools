use xrf_game_inventory::Inventory;
use xrf_game_objects::{ObjectAmmo, ObjectId, ObjectRegistry, ObjectWeapon};

use crate::config::weapon_config::WeaponConfig;
use crate::system::holder_context::HolderContext;
use crate::system::weapons::Weapons;

impl Weapons<'_> {
  /// `weapon`'s magazine row; an empty one for an object that keeps none.
  pub(crate) fn get_row(context: &HolderContext<'_>, weapon: ObjectId) -> ObjectWeapon {
    context
      .objects
      .get_weapons()
      .get(weapon)
      .copied()
      .unwrap_or(ObjectWeapon {
        rounds: 0,
        ammo_type: 0,
        addon_flags: 0,
      })
  }

  /// `CWeapon::unlimited_ammo`: whether `weapon` in the holder's hands loads from nothing, a living holder whose trader
  /// row says so (`CAI_Stalker::unlimited_ammo`) and a loaded round that may be (`can_be_unlimited`).
  pub(crate) fn is_unlimited(&self, context: &HolderContext<'_>, (config, weapon): (&WeaponConfig, ObjectId)) -> bool {
    let is_holder_unlimited: bool = context
      .objects
      .get_traders()
      .get(context.holder)
      .is_some_and(|trader| trader.is_infinite_ammo)
      && context
        .objects
        .get_creatures()
        .get(context.holder)
        .is_some_and(|creature| creature.health > 0.0);

    is_holder_unlimited
      && config
        .ammo_classes
        .get(usize::from(Self::get_row(context, weapon).ammo_type))
        .is_some_and(|section| self.share_configs().get_ammo(section).can_be_unlimited)
  }

  /// The first box of ammo type `ammo_type` the holder carries with rounds left, in the inventory's order
  /// (`CInventory::GetAny`).
  pub(crate) fn find_box(context: &HolderContext<'_>, (config, ammo_type): (&WeaponConfig, u8)) -> Option<ObjectId> {
    let section: &str = config.ammo_classes.get(usize::from(ammo_type))?;

    Self::list_boxes(context.objects, context.inventory.get(), (context.holder, section))
      .into_iter()
      .next()
  }

  /// Rounds of ammo type `ammo_type` the holder carries in all its boxes.
  pub(crate) fn count_rounds(context: &HolderContext<'_>, (config, ammo_type): (&WeaponConfig, u8)) -> u32 {
    let Some(section) = config.ammo_classes.get(usize::from(ammo_type)) else {
      return 0;
    };

    Self::count_carried(context.objects, context.inventory.get(), (context.holder, section))
  }

  /// Rounds of ammo `section` that `owner` carries in all its boxes.
  pub fn count_carried(objects: &ObjectRegistry, inventory: Inventory<'_>, (owner, section): (ObjectId, &str)) -> u32 {
    Self::list_boxes(objects, inventory, (owner, section))
      .into_iter()
      .filter_map(|ammo| objects.get_ammo().get(ammo))
      .map(|ammo| u32::from(ammo.rounds))
      .sum()
  }

  /// Takes up to `wanted` rounds of ammo type `ammo_type` from the first box carried, throwing the box away once empty as
  /// `CWeaponAmmo::Get` and `ReloadMagazine` do. Answers the rounds taken; `None` with no box.
  pub(crate) fn take_rounds(
    context: &mut HolderContext<'_>,
    (config, ammo_type): (&WeaponConfig, u8),
    wanted: u16,
  ) -> Option<u16> {
    let ammo: ObjectId = Self::find_box(context, (config, ammo_type))?;
    let left: u16 = context.objects.get_ammo().get(ammo)?.rounds;
    let taken: u16 = left.min(wanted);

    if taken == left {
      context.objects.release(ammo);
    } else {
      context.objects.set_ammo(ammo, ObjectAmmo { rounds: left - taken });
    }

    Some(taken)
  }

  /// `UnloadMagazine` into the boxes: `rounds` of `section` go to the first box of it with room, then to new boxes made
  /// in the holder's hands as `SpawnAmmo` makes them, or, for an unlimited holder, nowhere.
  pub(crate) fn unload(&self, context: &mut HolderContext<'_>, (section, rounds): (&str, u16), is_unlimited: bool) {
    let size: u16 = context
      .inventory
      .items
      .get(section)
      .and_then(|item| item.box_size)
      .unwrap_or(0);

    if size == 0 {
      return;
    }

    let mut left: u16 = rounds;

    if let Some((ammo, held)) = Self::list_boxes(context.objects, context.inventory.get(), (context.holder, section))
      .into_iter()
      .filter_map(|ammo| Some((ammo, context.objects.get_ammo().get(ammo)?.rounds)))
      .find(|(_, held)| *held < size)
    {
      let added: u16 = left.min(size - held);

      context.objects.set_ammo(ammo, ObjectAmmo { rounds: held + added });
      left -= added;
    }

    while left > 0 && !is_unlimited {
      let Ok(ammo) = context.inventory.give(context.objects, (context.holder, section)) else {
        log::warn!("Weapon unload could not make a box of '{section}'");

        return;
      };
      let added: u16 = left.min(size);

      context.objects.set_ammo(ammo, ObjectAmmo { rounds: added });
      left -= added;
    }
  }

  /// `owner`'s boxes of `section` with rounds left, in the inventory's order.
  fn list_boxes(
    objects: &ObjectRegistry,
    inventory: Inventory<'_>,
    (owner, section): (ObjectId, &str),
  ) -> Vec<ObjectId> {
    inventory
      .list(objects, owner)
      .into_iter()
      .map(|(item, _)| item)
      .filter(|item| {
        objects
          .get_records()
          .get(*item)
          .is_some_and(|record| record.section == section)
          && objects.get_ammo().get(*item).is_some_and(|ammo| ammo.rounds > 0)
      })
      .collect()
  }
}
