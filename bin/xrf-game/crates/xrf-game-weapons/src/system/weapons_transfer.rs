use xrf_game_objects::{EntityName, ObjectId, ObjectLifecycle, ObjectRegistry, ObjectTransfer, ObjectWeapon};
use xrf_game_world::{Online, Store};

use crate::config::weapon_configs::WeaponConfigs;
use crate::inventory::holder_inventory::HolderInventory;
use crate::state::weapon_item::WeaponItem;
use crate::system::weapons::Weapons;

impl Weapons<'_> {
  /// Settles the weapons and the attachments that changed holder in `lifecycle`, however they did.
  ///
  /// A weapon in new hands is in its own attack again, since most creatures use no other. An attachment with a second
  /// attack is unloaded once it is in no weapon, so its rounds are never out of reach in the pack.
  pub fn settle_transfers(
    configs: &WeaponConfigs,
    items: &mut Store<WeaponItem, Online>,
    objects: &mut ObjectRegistry,
    inventory: &mut dyn HolderInventory,
    lifecycle: &ObjectLifecycle,
    tick: u64,
  ) {
    for transfer in lifecycle.get_transfers() {
      if transfer.from != transfer.to
        && items.get(transfer.object).is_some_and(|item| item.is_secondary)
        && let Some(mut item) = items.get_mut(transfer.object, tick)
      {
        item.is_secondary = false;
      }

      Self::unload_detached(configs, objects, inventory, transfer);
    }
  }

  /// Unloads the attachment of `transfer` if it is in no weapon now. Its rounds go to who carries it, else to who did,
  /// as when it is dropped or put in a box. They stay in it where neither can take them.
  fn unload_detached(
    configs: &WeaponConfigs,
    objects: &mut ObjectRegistry,
    inventory: &mut dyn HolderInventory,
    transfer: &ObjectTransfer,
  ) {
    let attachment: ObjectId = transfer.object;
    let Some(row) = objects
      .get_weapons()
      .get(attachment)
      .copied()
      .filter(|row| row.rounds > 0)
    else {
      return;
    };
    let Some(ammo): Option<&EntityName> = configs.find_attachment_ammo(&transfer.entity, row.ammo_type) else {
      return;
    };
    // It may be fitted in another attachment of the weapon. What lies loose in either is not fitted.
    let is_fitted: bool = std::iter::successors(objects.get_parent(attachment), |parent| objects.get_parent(*parent))
      .any(|parent| {
        objects
          .get_entity(parent)
          .is_some_and(|entity| configs.get(entity).is_some())
          && inventory.list_fitted(objects, parent).contains(&attachment)
      });

    if is_fitted {
      return;
    }

    let Some(holder) = [transfer.to, transfer.from]
      .into_iter()
      .flatten()
      .find(|holder| objects.is_alive(*holder))
    else {
      return;
    };
    let left: u16 = Self::fill_box(objects, inventory, holder, ammo, row.rounds);
    let rounds: u16 = Self::give_boxes(objects, inventory, holder, ammo, left);

    objects.set_weapon(attachment, ObjectWeapon { rounds, ..row });
  }
}
