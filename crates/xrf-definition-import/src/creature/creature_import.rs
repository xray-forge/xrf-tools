use xrf_collections::BTreeSet;
use xrf_error::XrfResult;
use xrf_ltx::Ltx;
use xrf_spawn::{AlifeClass, ClsId};

use crate::creature::creature_body_import::CreatureBodyImport;
use crate::creature::creature_health_import::CreatureHealthImport;
use crate::creature::creature_perception_import::CreaturePerceptionImport;
use crate::creature::creature_sections::CreatureSections;
use crate::creature::hit_immunities_import::HitImmunitiesImport;
use crate::creature::imported_creature::ImportedCreature;
use crate::creature::shared_definition::SharedDefinition;
use crate::creature::shared_definitions::SharedDefinitions;
use crate::import::definition_import_file::DefinitionImportFile;
use crate::import::definition_import_note::DefinitionImportNote;
use crate::import::definition_text::DefinitionText;

/// Every creature section being read, with the definitions they share.
#[derive(Default)]
pub(crate) struct CreatureImport<'a> {
  creatures: Vec<ImportedCreature<'a>>,
  healths: SharedDefinitions,
  bodies: SharedDefinitions,
  perceptions: SharedDefinitions,
}

impl<'a> CreatureImport<'a> {
  /// Reads every section of `system` whose class makes a creature. Sections alike in a part share its definition; no
  /// creature gives no file.
  ///
  /// # Errors
  ///
  /// Returns an error when a value would not read back from the file as it is.
  pub(crate) fn read_all(
    system: &'a Ltx,
    notes: &'a mut Vec<DefinitionImportNote>,
  ) -> XrfResult<Vec<DefinitionImportFile>> {
    let mut sections: CreatureSections<'a> = CreatureSections::new(system, notes);
    let mut names: BTreeSet<String> = BTreeSet::new();
    let mut import: Self = Self::default();

    for (section_name, _) in system {
      let class: Option<AlifeClass> = sections
        .get(section_name)
        .and_then(|section| ClsId::from_class_name(section.get("class")?.trim()))
        .map(|class| AlifeClass::from_cls_id(&class))
        .filter(AlifeClass::is_creature);

      if let Some(class) = class
        && names.insert(DefinitionText::get_name(section_name))
      {
        import.read(&mut sections, section_name, &class);
      }
    }

    if import.creatures.is_empty() {
      Ok(Vec::new())
    } else {
      import.write(&mut sections)
    }
  }

  /// Reads creature section `section_name` of `class`. What it shares takes the name of its health, or its own.
  fn read(&mut self, sections: &mut CreatureSections<'a>, section_name: &str, class: &AlifeClass) {
    let Some(section) = sections.get(section_name) else {
      return;
    };
    let name: String = DefinitionText::get_name(section_name);
    let shared_name: Option<String> = CreatureHealthImport::get_name(section);
    let shared_name: Option<&str> = shared_name.as_deref();
    let health: Option<usize> = CreatureHealthImport::read(sections, section_name, section, class)
      .map(|health| self.healths.add(&name, health, shared_name));
    let body: Option<usize> =
      CreatureBodyImport::read(sections, section_name, section).map(|body| self.bodies.add(&name, body, shared_name));
    let perception: Option<usize> = (*class != AlifeClass::SeActor).then(|| {
      let perception: SharedDefinition = CreaturePerceptionImport::read(sections, section_name, section);

      self.perceptions.add(&name, perception, shared_name)
    });

    self.creatures.push(ImportedCreature {
      name,
      health,
      immunities: health.and(section.get("immunities_sect")).map(str::trim),
      body,
      perception,
    });
  }

  /// Writes the creatures and what they name, each kind in a file of its own.
  fn write(self, sections: &mut CreatureSections<'_>) -> XrfResult<Vec<DefinitionImportFile>> {
    let mut creatures: DefinitionText = DefinitionText::default();
    let mut healths: DefinitionText = DefinitionText::default();
    let mut immunities: DefinitionText = DefinitionText::default();
    let mut bodies: DefinitionText = DefinitionText::default();
    let mut perceptions: DefinitionText = DefinitionText::default();
    let health_names: Vec<String> = self.healths.write(CreatureHealthImport::KIND, &mut healths);
    let body_names: Vec<String> = self.bodies.write(CreatureBodyImport::KIND, &mut bodies);
    let perception_names: Vec<String> = self.perceptions.write(CreaturePerceptionImport::KIND, &mut perceptions);
    let mut written: BTreeSet<&str> = BTreeSet::new();

    for creature in &self.creatures {
      creatures.push_header(&format!("creature.{}", creature.name));

      if let Some(health) = creature.health {
        creatures.push_field("health", &health_names[health]);
      }

      if let Some(name) = creature.immunities {
        creatures.push_field("immunities", DefinitionText::get_name(name));

        if written.insert(name) {
          HitImmunitiesImport::read(sections, name).write(
            &format!("{}.{}", HitImmunitiesImport::KIND, DefinitionText::get_name(name)),
            &mut immunities,
          );
        }
      }

      if let Some(body) = creature.body {
        creatures.push_field("body", &body_names[body]);
      }

      if let Some(perception) = creature.perception {
        creatures.push_field("perception", &perception_names[perception]);
      }
    }

    [
      (creatures, "creatures/creatures.ltx"),
      (healths, "creatures/health.ltx"),
      (immunities, "creatures/immunities.ltx"),
      (bodies, "creatures/bodies.ltx"),
      (perceptions, "creatures/perception.ltx"),
    ]
    .into_iter()
    .filter(|(text, _)| !text.is_empty())
    .map(|(text, path)| text.into_file(path))
    .collect()
  }
}
