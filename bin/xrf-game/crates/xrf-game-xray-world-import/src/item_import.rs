use xray_spawn::{AlifeObjectInherited, AlifeObjectItemWeapon};
use xrf_game_inventory::{ItemAddon, ItemPart};
use xrf_game_objects::ObjectItem;

/// Reader of what an item's spawn packets tell beyond its definition.
pub(crate) struct ItemImport;

impl ItemImport {
  /// Returns the part of the item that `inherited` tells of; `None` for anything else, and for an item like a new one.
  ///
  /// The size of a full box is not in the packets, so every ammo box has a part.
  /// `name` is its object's, for the log.
  pub(crate) fn read_part(name: &str, inherited: &AlifeObjectInherited) -> Option<ItemPart> {
    let weapon: Option<&AlifeObjectItemWeapon> = inherited.get_weapon();
    // The engine takes a weapon's condition from its update packet, not its spawn packet. It is packed in a byte there,
    // and a full one unpacks just under 1.
    let condition: f32 = match weapon {
      Some(weapon) if weapon.update_condition == u8::MAX => ObjectItem::NEW_CONDITION,
      Some(weapon) => weapon.get_update_condition(),
      None => inherited.get_item()?.condition,
    };
    let part: ItemPart = ItemPart {
      condition: (condition < ObjectItem::NEW_CONDITION).then_some(condition),
      rounds: match (inherited, weapon) {
        (AlifeObjectInherited::CseAlifeItemAmmo(ammo), _) => Some(ammo.update_ammo_left),
        (_, Some(weapon)) => Some(weapon.update_ammo_elapsed).filter(|rounds| *rounds > 0),
        _ => None,
      },
      addons: weapon.map_or_else(Vec::new, |weapon| {
        ItemAddon::ALL
          .into_iter()
          .filter(|addon| weapon.update_addon_flags & addon.get_kind().get_flag() != 0)
          .collect()
      }),
    };

    if weapon.is_some_and(|weapon| weapon.update_ammo_type != 0) {
      log::warn!("Weapon '{name}' is loaded with its first ammo type, not the one the spawn gives");
    }

    (part != ItemPart::default()).then_some(part)
  }
}
