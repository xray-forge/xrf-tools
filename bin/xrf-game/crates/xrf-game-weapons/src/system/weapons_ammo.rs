use xrf_game_objects::{EntityName, ObjectAmmo, ObjectId, ObjectRegistry, ObjectWeapon};

use crate::config::weapon_config::WeaponConfig;
use crate::inventory::holder_inventory::HolderInventory;
use crate::state::weapon_hand::WeaponHand;
use crate::system::holder_context::HolderContext;
use crate::system::weapons::Weapons;

impl Weapons<'_> {
  /// Returns what is in the magazine of the weapon in `hand`, or an empty row for one that nothing was loaded in.
  pub(crate) fn get_row(context: &HolderContext<'_>, hand: &WeaponHand) -> ObjectWeapon {
    context
      .objects
      .get_magazine(hand.get_magazine())
      .copied()
      .unwrap_or(ObjectWeapon::NEW)
  }

  /// Returns whether the holder loads ammo type `ammo_type` without a box, as X-Ray's `CWeapon::unlimited_ammo`.
  ///
  /// The holder must be alive with unlimited ammo in its trader row (`CAI_Stalker::unlimited_ammo`), and the round must
  /// allow it (`can_be_unlimited`).
  pub(crate) fn is_unlimited(&self, context: &HolderContext<'_>, config: &WeaponConfig, ammo_type: u8) -> bool {
    let is_holder_unlimited: bool = context
      .objects
      .get_traders()
      .get(context.holder)
      .is_some_and(|trader| trader.is_infinite_ammo)
      && context.objects.is_alive(context.holder);

    is_holder_unlimited
      && config
        .get_loaded_ammo(ammo_type)
        .is_some_and(|entity| self.share_configs().get_ammo(entity).can_be_unlimited)
  }

  /// Returns the first box of ammo type `ammo_type` with rounds left that the holder carries, in inventory order
  /// (`CInventory::GetAny`).
  pub(crate) fn find_box(context: &HolderContext<'_>, config: &WeaponConfig, ammo_type: u8) -> Option<ObjectId> {
    let entity: &EntityName = config.ammo_classes.get(usize::from(ammo_type))?;

    context
      .inventory
      .list_ready(context.objects, context.holder)
      .into_iter()
      .find(|item| Self::is_box_of(context.objects, *item, entity))
  }

  /// Returns the rounds of ammo type `ammo_type` in all boxes the holder carries.
  pub(crate) fn count_rounds(context: &HolderContext<'_>, config: &WeaponConfig, ammo_type: u8) -> u32 {
    let Some(entity) = config.ammo_classes.get(usize::from(ammo_type)) else {
      return 0;
    };
    let items: Vec<ObjectId> = context.inventory.list_ready(context.objects, context.holder);

    Self::count_carried(context.objects, &items, entity)
  }

  /// Returns the rounds of ammo `entity` in the boxes among `items`.
  pub fn count_carried(objects: &ObjectRegistry, items: &[ObjectId], entity: &EntityName) -> u32 {
    items
      .iter()
      .filter(|item| Self::is_box_of(objects, **item, entity))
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

  /// Puts the rounds of `row`, a magazine of a weapon of `config`, back into boxes as [`Self::unload`] does.
  pub(crate) fn unload_row(&self, context: &mut HolderContext<'_>, config: &WeaponConfig, row: ObjectWeapon) {
    if row.rounds > 0
      && let Some(entity) = config.get_loaded_ammo(row.ammo_type)
    {
      let is_unlimited: bool = self.is_unlimited(context, config, row.ammo_type);

      self.unload(context, entity, row.rounds, is_unlimited);
    }
  }

  /// Puts `rounds` of `entity` into the first box with room, then into new boxes in the holder's hands
  /// (`UnloadMagazine`, `SpawnAmmo`). An unlimited holder gets no new boxes.
  pub(crate) fn unload(&self, context: &mut HolderContext<'_>, entity: &EntityName, rounds: u16, is_unlimited: bool) {
    let left: u16 = Self::fill_box(context.objects, context.inventory, context.holder, entity, rounds);

    if !is_unlimited {
      Self::give_boxes(context.objects, context.inventory, context.holder, entity, left);
    }
  }

  /// Puts `rounds` of `entity` into the first box with room that `holder` has ready, and returns those left over.
  pub(crate) fn fill_box(
    objects: &mut ObjectRegistry,
    inventory: &dyn HolderInventory,
    holder: ObjectId,
    entity: &EntityName,
    rounds: u16,
  ) -> u16 {
    let size: u16 = inventory.get_box_size(entity).unwrap_or(0);
    let Some((ammo, held)) = inventory
      .list_ready(objects, holder)
      .into_iter()
      .filter(|item| Self::is_box_of(objects, *item, entity))
      .filter_map(|ammo| Some((ammo, objects.get_ammo().get(ammo)?.rounds)))
      .find(|(_, held)| *held < size)
    else {
      return rounds;
    };
    let added: u16 = rounds.min(size - held);

    objects.set_ammo(ammo, ObjectAmmo { rounds: held + added });

    rounds - added
  }

  /// Puts `rounds` of `entity` into new boxes in the hands of `holder`, and returns those that no box could be made
  /// for.
  pub(crate) fn give_boxes(
    objects: &mut ObjectRegistry,
    inventory: &mut dyn HolderInventory,
    holder: ObjectId,
    entity: &EntityName,
    rounds: u16,
  ) -> u16 {
    let size: u16 = inventory.get_box_size(entity).unwrap_or(0);
    let mut left: u16 = rounds;

    while left > 0 && size > 0 {
      let Some(ammo) = inventory.give(objects, holder, entity) else {
        log::warn!("Weapon unload could not make a box of '{entity}'");

        break;
      };
      let added: u16 = left.min(size);

      objects.set_ammo(ammo, ObjectAmmo { rounds: added });
      left -= added;
    }

    left
  }

  /// Returns whether `item` is a box of ammo `entity` with rounds left.
  fn is_box_of(objects: &ObjectRegistry, item: ObjectId, entity: &EntityName) -> bool {
    objects.get_entity(item) == Some(entity) && objects.get_ammo().get(item).is_some_and(|ammo| ammo.rounds > 0)
  }
}
