use xray_spawn::{AlifeObjectInherited, AlifeObjectItemWeapon, ClsId};
use xrf_game_contract::ItemType;
use xrf_game_definition::DefinitionWriter;
use xrf_game_objects::ObjectItem;
use xrf_ltx::Section;

use crate::entity::entity_section::EntitySection;
use crate::import::definition_import_note::DefinitionImportNote;
use crate::item::item_type_import::ItemTypeImport;
use crate::weapon::weapon_mount_import::WeaponMountImport;

/// Import of how a placed item differs from a new one.
pub(crate) struct PlacedItemImport;

impl PlacedItemImport {
  /// Bits of `elapsed_grenades` that count them. The others are their type (`pack_to_byte`).
  const GRENADES_MASK: u8 = 0b0011_1111;

  /// Writes to `placement`, of the header `header`, how the item that `inherited` tells of differs from a new one of
  /// `entity`. Anything else than an item writes nothing.
  pub(crate) fn write(
    placement: &mut DefinitionWriter,
    header: &str,
    inherited: &AlifeObjectInherited,
    entity: &EntitySection<'_>,
    mounts: &WeaponMountImport,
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
      let full: Option<u16> = Self::read_size(entity.section, "box_size");
      let rounds: u16 = Self::limit_rounds(header, ammo.update_ammo_left, full, notes);

      if full != Some(rounds) {
        placement.write("item.rounds", rounds);
      }
    }

    if let Some(weapon) = weapon {
      Self::write_weapon(placement, header, weapon, entity, mounts, notes);
    }
  }

  /// Writes what is loaded in `weapon` of `entity` and fitted to it. An addon that the entity has no place for is on
  /// none of its weapons in X-Ray either, whatever the packet says.
  fn write_weapon(
    placement: &mut DefinitionWriter,
    header: &str,
    weapon: &AlifeObjectItemWeapon,
    entity: &EntitySection<'_>,
    mounts: &WeaponMountImport,
    notes: &mut Vec<DefinitionImportNote>,
  ) {
    let magazine_size: Option<u16> = Self::read_size(entity.section, "ammo_mag_size").map(|size| size.max(1));
    let rounds: u16 = Self::limit_rounds(header, weapon.update_ammo_elapsed, magazine_size, notes);

    // Binoculars are a weapon in X-Ray and a knife has a magazine there, which nothing reads.
    if rounds > 0 && Self::is_loaded(entity.section) {
      placement.write("item.rounds", rounds);
    }

    let fitted: Vec<String> = mounts.list_fitted(&entity.definition_name, weapon.update_addon_flags);

    if !fitted.is_empty() {
      placement.write("item.fitted", fitted.join(", "));
    }

    if weapon.elapsed_grenades & Self::GRENADES_MASK != 0 {
      notes.push(DefinitionImportNote::of_key(
        header,
        "item.fitted",
        "has a grenade loaded in the spawn, and here the launcher starts empty",
      ));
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
}
