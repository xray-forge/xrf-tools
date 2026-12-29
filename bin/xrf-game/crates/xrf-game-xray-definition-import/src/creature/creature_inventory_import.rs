use xray_spawn::AlifeClass;
use xrf_game_definition::{DefinitionWriter, WrittenDefinition};
use xrf_game_inventory::{CreatureInventoryDefinition, InventoryConfig};

use crate::creature::creature_loadout_import::CreatureLoadoutImport;
use crate::creature::creature_sections::CreatureSections;
use crate::import::config_section::ConfigSection;

/// Import of a creature's inventory.
///
/// X-Ray's code gives the actor and stalkers their rules. A monster is written with an inventory where it may be made
/// with an item, as Call of Pripyat hides the inventories of its monsters (`CBaseMonster::cast_inventory_owner`).
pub(crate) struct CreatureInventoryImport;

impl CreatureInventoryImport {
  /// Section with the carry weight of owners that give none.
  const INVENTORY: &'static str = "inventory";

  /// Carry weight in kilograms where no section gives one.
  const DEFAULT_WEIGHT: f32 = 50.0;

  /// Reads the inventory of a creature `section` of `class`, or returns `None` for a creature that keeps none.
  pub(crate) fn read(
    sections: &mut CreatureSections<'_>,
    section: ConfigSection<'_>,
    class: &AlifeClass,
  ) -> Option<WrittenDefinition> {
    let mut inventory: DefinitionWriter = DefinitionWriter::new::<CreatureInventoryDefinition>();

    match class {
      AlifeClass::SeActor | AlifeClass::ClearSkySeActor => {
        inventory.write("max_weight", Self::read_weight(sections, section));
        inventory.write("is_weight_limited", false);
        inventory.write("has_belt", true);
        inventory.write("has_gear_bonus", true);
        inventory.write("is_auto_wield", true);
      }
      AlifeClass::SeStalker | AlifeClass::ClearSkySeStalker => {
        inventory.write("max_weight", Self::read_weight(sections, section));
        inventory.write(
          "refused_slots",
          format!("{}, {}", InventoryConfig::OUTFIT_SLOT, InventoryConfig::PDA_SLOT),
        );
      }
      AlifeClass::SeMonster | AlifeClass::ClearSkySeMonster if CreatureLoadoutImport::find_item(section).is_some() => {
        inventory.write("max_weight", Self::read_weight(sections, section));
      }
      _ => return None,
    }

    Some(inventory.finish())
  }

  /// Returns the carry weight of `section`, or else the one X-Ray gives every inventory.
  fn read_weight(sections: &mut CreatureSections<'_>, section: ConfigSection<'_>) -> f32 {
    if let Some(weight) = section.get_f32("inv_max_weight") {
      return weight;
    }

    match sections.get(Self::INVENTORY) {
      Some(inventory) => sections.require(Self::INVENTORY, inventory, "max_weight", Self::DEFAULT_WEIGHT),
      None => Self::DEFAULT_WEIGHT,
    }
  }
}
