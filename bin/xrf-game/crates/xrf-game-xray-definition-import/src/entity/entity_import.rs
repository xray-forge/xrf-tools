use xray_spawn::AlifeClass;
use xrf_collections::BTreeMap;
use xrf_game_alife::{AlifeScheduleRule, AlifeSwitching};
use xrf_game_definition::{DefinitionChoice, DefinitionWriter, WrittenDefinition};
use xrf_game_state::EntityDefinition;
use xrf_ltx::Section;

use crate::entity::entity_file::EntityFile;
use crate::entity::entity_section::EntitySection;
use crate::entity::entity_sections::EntitySections;
use crate::entity::imported_references::ImportedReferences;
use crate::import::definition_import_note::DefinitionImportNote;
use crate::import::definition_text::DefinitionText;
use crate::relation::relation_import::RelationImport;

/// Import of what a section's objects are: the definitions written for it, and what X-Ray's class and two of its keys
/// say.
pub(crate) struct EntityImport;

impl EntityImport {
  /// Reads the entity of each of `sections`, into one file for each group of classes. Each names the definitions that
  /// `references` has for it, and a squad its faction of `relations`.
  pub(crate) fn read_all(
    sections: &EntitySections<'_>,
    references: &ImportedReferences,
    relations: &RelationImport,
    notes: &mut Vec<DefinitionImportNote>,
  ) -> Vec<DefinitionText> {
    let mut texts: BTreeMap<EntityFile, DefinitionText> = BTreeMap::new();

    for EntitySection {
      name,
      definition_name,
      section,
      class,
    } in sections.iter()
    {
      let file: EntityFile = EntityFile::of_class(class);
      let faction: Option<&str> = if *class == AlifeClass::SimSquadScripted {
        relations.read_squad_faction(section).unwrap_or_else(|reason| {
          notes.push(DefinitionImportNote::of_key(name, "faction", reason));

          None
        })
      } else {
        None
      };

      texts
        .entry(file)
        .or_insert_with(|| DefinitionText::new(file.get_path()))
        .push(
          definition_name,
          &Self::read(class, section, references.get(definition_name), faction),
        );
    }

    texts.into_values().collect()
  }

  /// Returns whether objects of `class` have a physics shell in X-Ray (`CPhysicsShellHolder`), items and creatures
  /// aside. X-Ray gives inventory boxes none, but the game does.
  pub(crate) const fn is_solid(class: &AlifeClass) -> bool {
    matches!(
      class,
      AlifeClass::CseAlifeObjectPhysic
        | AlifeClass::CseAlifeObjectBreakable
        | AlifeClass::CseAlifePhSkeletonObject
        | AlifeClass::CseAlifeObjectHangingLamp
        | AlifeClass::CseAlifeCar
        | AlifeClass::CseAlifeHelicopter
        | AlifeClass::CseAlifeStationaryMGun
        | AlifeClass::CseAlifeObjectProjector
        | AlifeClass::CseAlifeInventoryBox
    )
  }

  /// Reads the entity of `class` and `faction` from `section`, naming the definitions of `references` by field.
  fn read(
    class: &AlifeClass,
    section: &Section,
    references: &[(&'static str, String)],
    faction: Option<&str>,
  ) -> WrittenDefinition {
    let mut entity: DefinitionWriter = DefinitionWriter::new::<EntityDefinition>();

    for (field, definition) in references {
      entity.write(field, definition);
    }

    if let Some(faction) = faction {
      entity.write("faction", faction);
    }

    entity.write("is_solid", Self::is_solid(class));
    entity.write("is_inventory_box", *class == AlifeClass::CseAlifeInventoryBox);
    entity.write("is_smart_terrain", *class == AlifeClass::SeSmartTerrain);
    entity.write("alife.switching", Self::read_switching(class).get_name());

    if let Some(schedule) = Self::read_schedule(class) {
      entity.write("alife.schedule", schedule.get_name());
    }

    for key in ["custom_data", "story_id"] {
      if let Some(value) = section.get(key).map(str::trim).filter(|value| !value.is_empty()) {
        entity.write(key, value);
      }
    }

    entity.finish()
  }

  /// Returns the switching of `class`, whose objects may otherwise go online and offline
  /// (`CSE_ALifeObject::can_switch_offline` and its overrides).
  pub(crate) const fn read_switching(class: &AlifeClass) -> AlifeSwitching {
    match class {
      AlifeClass::SimSquadScripted => AlifeSwitching::Group,
      AlifeClass::CseAlifeSpaceRestrictor
      | AlifeClass::CseAlifeAnomalousZone
      | AlifeClass::CseAlifeTorridZone
      | AlifeClass::CseAlifeZoneVisual
      | AlifeClass::CseAlifeTeamBaseZone
      | AlifeClass::SeSmartCover
      | AlifeClass::SeSmartTerrain
      | AlifeClass::SeLevelChanger
      | AlifeClass::CseAlifeObjectBreakable
      | AlifeClass::CseAlifeObjectClimable => AlifeSwitching::AlwaysOnline,
      AlifeClass::CseAlifeGraphPoint => AlifeSwitching::AlwaysOffline,
      _ => AlifeSwitching::ByDistance,
    }
  }

  /// Returns the rule that updates objects of `class` offline (`need_update`), or `None` for a class never updated: the
  /// actor, crows, phantoms, items, zones and physical objects.
  pub(crate) const fn read_schedule(class: &AlifeClass) -> Option<AlifeScheduleRule> {
    match class {
      AlifeClass::SeStalker | AlifeClass::SeMonster => Some(AlifeScheduleRule::Creature),
      AlifeClass::SeSmartTerrain => Some(AlifeScheduleRule::SmartTerrain),
      AlifeClass::SimSquadScripted => Some(AlifeScheduleRule::Group),
      _ => None,
    }
  }
}
