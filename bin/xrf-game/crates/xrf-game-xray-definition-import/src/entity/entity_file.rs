use xray_spawn::AlifeClass;

use crate::entity::entity_import::EntityImport;
use crate::entity::entity_sections::EntitySections;

/// File of entities, one for each group of classes.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub(crate) enum EntityFile {
  Creatures,
  Items,
  Projectiles,
  Props,
  Squads,
  Zones,
}

impl EntityFile {
  /// Returns the file for entities of `class`. Whatever is only a place, such as a smart terrain, a cover or a ladder,
  /// is among the zones.
  pub(crate) fn of_class(class: &AlifeClass) -> Self {
    if class.is_creature() {
      Self::Creatures
    } else if class.is_inventory_item() {
      Self::Items
    } else if EntitySections::is_projectile(class) {
      Self::Projectiles
    } else if EntityImport::is_solid(class) {
      Self::Props
    } else if *class == AlifeClass::SimSquadScripted {
      Self::Squads
    } else {
      Self::Zones
    }
  }

  /// Returns the file's path under a tree's `definitions`.
  pub(crate) const fn get_path(self) -> &'static str {
    match self {
      Self::Creatures => "entities/creatures.ltx",
      Self::Items => "entities/items.ltx",
      Self::Projectiles => "entities/projectiles.ltx",
      Self::Props => "entities/props.ltx",
      Self::Squads => "entities/squads.ltx",
      Self::Zones => "entities/zones.ltx",
    }
  }
}
