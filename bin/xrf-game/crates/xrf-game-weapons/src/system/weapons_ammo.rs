use xrf_game_objects::{ObjectAmmo, ObjectId, ObjectRegistry, ObjectWeapon};

use crate::config::weapon_config::WeaponConfig;
use crate::system::holder_context::HolderContext;
use crate::system::weapons::Weapons;

impl Weapons<'_> {
  /// Returns the magazine row of `weapon`, or an empty row for an object without one.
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

  /// Returns whether `weapon` loads without a box, as X-Ray's `CWeapon::unlimited_ammo`.
  ///
  /// The holder must be alive with unlimited ammo in its trader row (`CAI_Stalker::unlimited_ammo`), and the loaded
  /// round must allow it (`can_be_unlimited`).
  pub(crate) fn is_unlimited(&self, context: &HolderContext<'_>, config: &WeaponConfig, weapon: ObjectId) -> bool {
    let is_holder_unlimited: bool = context
      .objects
      .get_traders()
      .get(context.holder)
      .is_some_and(|trader| trader.is_infinite_ammo)
      && context.objects.is_alive(context.holder);

    is_holder_unlimited
      && config
        .ammo_classes
        .get(usize::from(Self::get_row(context, weapon).ammo_type))
        .is_some_and(|section| self.share_configs().get_ammo(section).can_be_unlimited)
  }

  /// Returns the first box of ammo type `ammo_type` with rounds left that the holder carries, in inventory order
  /// (`CInventory::GetAny`).
  pub(crate) fn find_box(context: &HolderContext<'_>, config: &WeaponConfig, ammo_type: u8) -> Option<ObjectId> {
    let section: &str = config.ammo_classes.get(usize::from(ammo_type))?;

    context
      .inventory
      .list_items(context.objects, context.holder)
      .into_iter()
      .find(|item| Self::is_box_of(context.objects, *item, section))
  }

  /// Returns the rounds of ammo type `ammo_type` in all boxes the holder carries.
  pub(crate) fn count_rounds(context: &HolderContext<'_>, config: &WeaponConfig, ammo_type: u8) -> u32 {
    let Some(section) = config.ammo_classes.get(usize::from(ammo_type)) else {
      return 0;
    };
    let items: Vec<ObjectId> = context.inventory.list_items(context.objects, context.holder);

    Self::count_carried(context.objects, &items, section)
  }

  /// Returns the rounds of ammo `section` in the boxes among `items`.
  pub fn count_carried(objects: &ObjectRegistry, items: &[ObjectId], section: &str) -> u32 {
    items
      .iter()
      .filter(|item| Self::is_box_of(objects, **item, section))
      .filter_map(|ammo| objects.get_ammo().get(*ammo))
      .map(|ammo| u32::from(ammo.rounds))
      .sum()
  }

  /// Takes up to `wanted` rounds of ammo type `ammo_type` from the first box carried, and returns how many it took, or
  /// `None` without a box. An emptied box is removed, as in X-Ray's `CWeaponAmmo::Get` and `ReloadMagazine`.
  pub(crate) fn take_rounds(
    context: &mut HolderContext<'_>,
    config: &WeaponConfig,
    ammo_type: u8,
    wanted: u16,
  ) -> Option<u16> {
    let ammo: ObjectId = Self::find_box(context, config, ammo_type)?;
    let left: u16 = context.objects.get_ammo().get(ammo)?.rounds;
    let taken: u16 = left.min(wanted);

    if taken == left {
      context.objects.release(ammo);
    } else {
      context.objects.set_ammo(ammo, ObjectAmmo { rounds: left - taken });
    }

    Some(taken)
  }

  /// Puts `rounds` of `section` into the first box with room, then into new boxes in the holder's hands
  /// (`UnloadMagazine`, `SpawnAmmo`). An unlimited holder gets no new boxes.
  pub(crate) fn unload(&self, context: &mut HolderContext<'_>, section: &str, rounds: u16, is_unlimited: bool) {
    let size: u16 = context.inventory.get_box_size(section).unwrap_or(0);

    if size == 0 {
      return;
    }

    let mut left: u16 = rounds;

    if let Some((ammo, held)) = context
      .inventory
      .list_items(context.objects, context.holder)
      .into_iter()
      .filter(|item| Self::is_box_of(context.objects, *item, section))
      .filter_map(|ammo| Some((ammo, context.objects.get_ammo().get(ammo)?.rounds)))
      .find(|(_, held)| *held < size)
    {
      let added: u16 = left.min(size - held);

      context.objects.set_ammo(ammo, ObjectAmmo { rounds: held + added });
      left -= added;
    }

    while left > 0 && !is_unlimited {
      let Some(ammo) = context.inventory.give(context.objects, context.holder, section) else {
        log::warn!("Weapon unload could not make a box of '{section}'");

        return;
      };
      let added: u16 = left.min(size);

      context.objects.set_ammo(ammo, ObjectAmmo { rounds: added });
      left -= added;
    }
  }

  /// Returns whether `item` is a box of ammo `section` with rounds left.
  fn is_box_of(objects: &ObjectRegistry, item: ObjectId, section: &str) -> bool {
    objects
      .get_records()
      .get(item)
      .is_some_and(|record| record.section == section)
      && objects.get_ammo().get(item).is_some_and(|ammo| ammo.rounds > 0)
  }
}
