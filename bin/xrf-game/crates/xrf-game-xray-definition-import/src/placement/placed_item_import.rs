use xray_spawn::{AlifeObjectInherited, AlifeObjectItemWeapon, ClsId};
use xrf_game_contract::ItemType;
use xrf_game_definition::{DefinitionChoice, DefinitionWriter};
use xrf_game_inventory::ItemAddon;
use xrf_game_objects::ObjectItem;
use xrf_ltx::Section;
use xrf_weapon::WeaponAddonStatus;

use crate::import::definition_import_note::DefinitionImportNote;
use crate::item::item_type_import::ItemTypeImport;

/// Import of how a placed item differs from a new one.
pub(crate) struct PlacedItemImport;

impl PlacedItemImport {
  /// Writes to `placement`, of the header `header`, how the item that `inherited` tells of differs from a new one of
  /// `section`. Anything else than an item writes nothing.
  pub(crate) fn write(
    placement: &mut DefinitionWriter,
    header: &str,
    inherited: &AlifeObjectInherited,
    section: &Section,
    notes: &mut Vec<DefinitionImportNote>,
  ) {
    let weapon: Option<&AlifeObjectItemWeapon> = inherited.get_weapon();
    // The engine takes a weapon's condition from its update packet, not its spawn packet. It is packed in a byte there,
    // and a full one unpacks just under 1.
    let condition: f32 = match (weapon, inherited.get_item()) {
      (Some(weapon), _) if weapon.update_condition == u8::MAX => ObjectItem::NEW_CONDITION,
      (Some(weapon), _) => weapon.get_update_condition(),
      (None, Some(item)) => item.condition,
      (None, None) => return,
    };

    if condition < ObjectItem::NEW_CONDITION {
      placement.write("item.condition", condition.max(0.0));
    }

    if let AlifeObjectInherited::CseAlifeItemAmmo(ammo) = inherited {
      let full: Option<u16> = Self::read_size(section, "box_size");
      let rounds: u16 = Self::limit_rounds(header, ammo.update_ammo_left, full, notes);

      if full != Some(rounds) {
        placement.write("item.rounds", rounds);
      }
    }

    if let Some(weapon) = weapon {
      Self::write_weapon(placement, header, weapon, section, notes);
    }
  }

  /// Writes what is loaded in `weapon` of `section` and fitted to it. An addon that the section has no place for is on
  /// none of its weapons in X-Ray either, whatever the packet says.
  fn write_weapon(
    placement: &mut DefinitionWriter,
    header: &str,
    weapon: &AlifeObjectItemWeapon,
    section: &Section,
    notes: &mut Vec<DefinitionImportNote>,
  ) {
    let magazine_size: Option<u16> = Self::read_size(section, "ammo_mag_size").map(|size| size.max(1));
    let rounds: u16 = Self::limit_rounds(header, weapon.update_ammo_elapsed, magazine_size, notes);

    // Binoculars are a weapon in X-Ray and a knife has a magazine there, which nothing reads.
    if rounds > 0 && Self::is_loaded(section) {
      placement.write("item.rounds", rounds);
    }

    let addons: Vec<&str> = ItemAddon::ALL
      .into_iter()
      .filter(|addon| weapon.update_addon_flags & addon.get_kind().get_flag() != 0 && Self::has_place(section, *addon))
      .map(|addon| addon.get_name())
      .collect();

    if !addons.is_empty() {
      placement.write("item.addons", addons.join(", "));
    }

    if weapon.update_ammo_type != 0 {
      notes.push(DefinitionImportNote::of_key(
        header,
        "item.rounds",
        "are of the weapon's first ammo type, not of the one the spawn loads",
      ));
    }
  }

  /// Returns `rounds`, or `most` with a note when they are more, which the game refuses.
  fn limit_rounds(header: &str, rounds: u16, most: Option<u16>, notes: &mut Vec<DefinitionImportNote>) -> u16 {
    match most {
      Some(most) if rounds > most => {
        notes.push(DefinitionImportNote::of_key(
          header,
          "item.rounds",
          format!("are {rounds} in the spawn, and {most} here, as it holds no more"),
        ));

        most
      }
      _ => rounds,
    }
  }

  /// Returns the number of rounds that `section` gives in `key`, without a fraction.
  fn read_size(section: &Section, key: &str) -> Option<u16> {
    let size: f32 = section.get(key)?.trim().parse().ok()?;

    Some(size.trunc().clamp(0.0, f32::from(u16::MAX)) as u16)
  }

  /// Returns whether a weapon of `section` takes ammo.
  fn is_loaded(section: &Section) -> bool {
    section
      .get("class")
      .and_then(|class| ClsId::from_class_name(class.trim()))
      .is_some_and(|class| matches!(ItemTypeImport::read(&class), ItemType::Firearm | ItemType::Launcher))
  }

  fn has_place(section: &Section, addon: ItemAddon) -> bool {
    section
      .get(&format!("{}_status", addon.get_name()))
      .and_then(|status| status.trim().parse().ok())
      .and_then(WeaponAddonStatus::from_number)
      .is_some_and(|status| status != WeaponAddonStatus::Disabled)
  }
}
