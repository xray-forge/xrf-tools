use std::borrow::Cow;

use xray_spawn::AlifeClass;
use xrf_game_config::SectionNames;
use xrf_game_definition::{DefinitionWriter, WrittenDefinition};
use xrf_game_inventory::LoadoutDefinition;

use crate::creature::creature_sections::CreatureSections;
use crate::import::config_section::ConfigSection;

/// Import of the item a monster may be made with (`CSE_ALifeMonsterBase::on_spawn`). Stalkers get theirs from their
/// characters, and the player from the spawn.
pub(crate) struct CreatureLoadoutImport;

impl CreatureLoadoutImport {
  /// Reads the loadout of creature section `name` of `class`, or returns `None` for a creature that starts with none.
  /// An item that no section defines is noted.
  pub(crate) fn read(
    sections: &mut CreatureSections<'_>,
    name: &str,
    section: ConfigSection<'_>,
    class: &AlifeClass,
  ) -> Option<WrittenDefinition> {
    if !matches!(class, AlifeClass::SeMonster | AlifeClass::ClearSkySeMonster) {
      return None;
    }

    let (item, chance): (&str, f32) = Self::find_item(section)?;
    let mut loadout: DefinitionWriter = DefinitionWriter::new::<LoadoutDefinition>();

    sections.find_named(
      name,
      section,
      "Spawn_Inventory_Item_Section",
      "it is made without the item",
    )?;

    let name: Cow<'_, str> = SectionNames::get_name(item);

    loadout.write(&format!("items.{name}.item"), &name);
    loadout.write(&format!("items.{name}.chance"), chance);

    Some(loadout.finish())
  }

  /// Returns the item section that a monster `section` may be made with and its chance, or `None` for no item or no
  /// chance.
  pub(crate) fn find_item(section: ConfigSection<'_>) -> Option<(&str, f32)> {
    let chance: f32 = section.get_f32("Spawn_Inventory_Item_Probability").unwrap_or(0.0);

    section
      .get("Spawn_Inventory_Item_Section")
      .map(str::trim)
      .filter(|item| !item.is_empty() && chance > 0.0)
      .map(|item| (item, chance.min(1.0)))
  }
}
