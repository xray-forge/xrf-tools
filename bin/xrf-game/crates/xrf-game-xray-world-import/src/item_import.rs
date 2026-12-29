use xray_spawn::{AlifeObjectInherited, AlifeObjectItemWeapon};
use xrf_game_inventory::ItemPart;
use xrf_game_objects::{ObjectItem, ObjectWeapon};

/// Reader of what an item's spawn packets tell beyond its definition.
pub(crate) struct ItemImport;

impl ItemImport {
  /// Returns the part of the item that `inherited` tells of; `None` for anything else, and for an item like a new one.
  ///
  /// The size of a full box is not in the packets, so every ammo box has a part.
  pub(crate) fn read_part(inherited: &AlifeObjectInherited) -> Option<ItemPart> {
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
      box_rounds: match inherited {
        AlifeObjectInherited::CseAlifeItemAmmo(ammo) => Some(ammo.update_ammo_left),
        _ => None,
      },
      weapon: weapon
        .map(|weapon| ObjectWeapon {
          rounds: weapon.update_ammo_elapsed,
          ammo_type: weapon.update_ammo_type,
          addon_flags: weapon.update_addon_flags,
        })
        .filter(|weapon| *weapon != ObjectWeapon::NEW),
    };

    (part != ItemPart::default()).then_some(part)
  }
}
