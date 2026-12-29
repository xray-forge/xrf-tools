use xray_spawn::{AlifeClass, ClsId};
use xrf_collections::BTreeMap;
use xrf_game_alife::{AlifeScheduleRule, AlifeSwitching};
use xrf_game_config::SectionNames;
use xrf_game_definition::{DefinitionChoice, DefinitionWriter, WrittenDefinition};
use xrf_game_state::EntityDefinition;
use xrf_ltx::Section;

use crate::entity::entity_file::EntityFile;
use crate::entity::imported_references::ImportedReferences;
use crate::import::config_reader::ConfigReader;
use crate::import::definition_import_note::DefinitionImportNote;
use crate::import::definition_text::DefinitionText;

/// Import of what a section's objects are: the definitions written for it, and what X-Ray's class and two of its keys
/// say.
pub(crate) struct EntityImport;

impl EntityImport {
  /// Reads the entity of every section of `config` whose class makes an object, into one file for each group of
  /// classes. Each names the definitions that `references` has for it. A section that takes the name of one of another
  /// group is noted.
  pub(crate) fn read_all(
    config: &ConfigReader<'_>,
    references: &ImportedReferences,
    notes: &mut Vec<DefinitionImportNote>,
  ) -> Vec<DefinitionText> {
    let mut texts: BTreeMap<EntityFile, DefinitionText> = BTreeMap::new();
    let mut written: BTreeMap<String, (&str, EntityFile)> = BTreeMap::new();

    // The sections are not opened, so keys of zones and props that nothing reads are not noted one by one.
    for (section_name, section) in config.get_system() {
      let Some(class) = Self::read_class(section) else {
        continue;
      };
      let file: EntityFile = EntityFile::of_class(&class);
      let name: String = SectionNames::get_name(section_name).into_owned();

      if let Some((first, first_file)) = written.get(&name) {
        // The imports of items and creatures note those of their own.
        if *first_file != file || !matches!(file, EntityFile::Creatures | EntityFile::Items) {
          notes.push(DefinitionImportNote::of_section(
            section_name,
            &format!("takes the same name as [{first}], so its objects are of that entity"),
          ));
        }

        continue;
      }

      texts
        .entry(file)
        .or_insert_with(|| DefinitionText::new(file.get_path()))
        .push(&name, &Self::read(&class, section, references.get(&name)));
      written.insert(name, (section_name, file));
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

  /// Returns the class of `section`; `None` without one or for one that makes no object in A-Life.
  fn read_class(section: &Section) -> Option<AlifeClass> {
    let class: AlifeClass = AlifeClass::from_cls_id(&ClsId::from_class_name(section.get("class")?.trim())?);

    (!matches!(class, AlifeClass::Unknown | AlifeClass::CseAlifeTrader)).then_some(class)
  }

  /// Reads the entity of `class` from `section`, naming the definitions of `references` by field.
  fn read(class: &AlifeClass, section: &Section, references: &[(&'static str, String)]) -> WrittenDefinition {
    let mut entity: DefinitionWriter = DefinitionWriter::new::<EntityDefinition>();

    for (field, definition) in references {
      entity.write(field, definition);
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
  const fn read_switching(class: &AlifeClass) -> AlifeSwitching {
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
  const fn read_schedule(class: &AlifeClass) -> Option<AlifeScheduleRule> {
    match class {
      AlifeClass::SeStalker | AlifeClass::SeMonster => Some(AlifeScheduleRule::Creature),
      AlifeClass::SeSmartTerrain => Some(AlifeScheduleRule::SmartTerrain),
      AlifeClass::SimSquadScripted => Some(AlifeScheduleRule::Group),
      _ => None,
    }
  }
}
