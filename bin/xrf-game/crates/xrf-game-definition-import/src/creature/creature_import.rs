use xrf_collections::BTreeSet;
use xrf_game_config::SectionNames;
use xrf_game_definition::{DefinitionWriter, WrittenDefinition};
use xrf_game_state::CreatureDefinition;
use xrf_ltx::{Ltx, Section};
use xrf_spawn::AlifeClass;

use crate::creature::creature_attack_import::CreatureAttackImport;
use crate::creature::creature_body_import::CreatureBodyImport;
use crate::creature::creature_health_import::CreatureHealthImport;
use crate::creature::creature_locomotion_import::CreatureLocomotionImport;
use crate::creature::creature_part::{CreaturePart, CreaturePartReader};
use crate::creature::creature_perception_import::CreaturePerceptionImport;
use crate::creature::creature_sections::CreatureSections;
use crate::creature::creature_stagger_import::CreatureStaggerImport;
use crate::creature::hit_immunities_import::HitImmunitiesImport;
use crate::creature::imported_creature::ImportedCreature;
use crate::creature::shared_definitions::SharedDefinitions;
use crate::import::definition_import_note::DefinitionImportNote;
use crate::import::definition_text::DefinitionText;
use crate::import::object_section::ObjectSection;
use crate::import::object_sections::ObjectSections;

/// Import of every creature section, with the definitions creatures share.
pub(crate) struct CreatureImport<'a> {
  creatures: Vec<ImportedCreature<'a>>,
  /// Parts creatures are made of, in the order they are written.
  parts: Vec<CreaturePart>,
}

impl<'a> CreatureImport<'a> {
  const HEALTH: &'static str = "health";

  /// Reads every section of `system` whose class makes a creature. Sections with an equal part share its definition.
  pub(crate) fn read_all(system: &'a Ltx, notes: &'a mut Vec<DefinitionImportNote>) -> Vec<DefinitionText> {
    let objects: ObjectSections<'a> = ObjectSections::read(system, AlifeClass::is_creature, notes);
    let mut sections: CreatureSections<'a> = CreatureSections::new(system, notes);
    let mut import: Self = Self {
      creatures: Vec::new(),
      parts: Self::list_parts(),
    };

    for object in objects.iter() {
      import.read(&mut sections, object);
    }

    import.write(&mut sections)
  }

  /// Lists the parts creatures are made of, each with its reader.
  fn list_parts() -> Vec<CreaturePart> {
    let create = |field: &'static str, path: &'static str, read: CreaturePartReader| CreaturePart {
      field,
      path,
      read,
      definitions: SharedDefinitions::default(),
    };

    vec![
      create(Self::HEALTH, "creatures/health.ltx", CreatureHealthImport::read),
      create("body", "creatures/bodies.ltx", |sections, name, section, _| {
        CreatureBodyImport::read(sections, name, section)
      }),
      create(
        "perception",
        "creatures/perception.ltx",
        // The player perceives for itself.
        |sections, name, section, class| {
          (*class != AlifeClass::SeActor).then(|| CreaturePerceptionImport::read(sections, name, section))
        },
      ),
      create("stagger", "creatures/staggers.ltx", |sections, name, section, _| {
        CreatureStaggerImport::read(sections, name, section)
      }),
      create("attack", "creatures/attacks.ltx", |sections, name, section, _| {
        CreatureAttackImport::read(sections, name, section)
      }),
      create(
        "locomotion",
        "creatures/locomotion.ltx",
        |sections, name, section, _| CreatureLocomotionImport::read(sections, name, section),
      ),
    ]
  }

  /// Reads one creature. Its shared definitions take the name of its health, or else its own.
  fn read(&mut self, sections: &mut CreatureSections<'a>, object: &ObjectSection<'a>) {
    let section: &'a Section = object.section;
    let shared_name: Option<String> = CreatureHealthImport::get_name(section);
    let parts: Vec<Option<usize>> = self
      .parts
      .iter_mut()
      .map(|part| {
        let definition: WrittenDefinition = (part.read)(sections, object.name, section, &object.alife_class)?;

        Some(
          part
            .definitions
            .add(&object.definition_name, definition, shared_name.as_deref()),
        )
      })
      .collect();
    let has_health: bool = self
      .parts
      .iter()
      .zip(&parts)
      .any(|(part, index)| part.field == Self::HEALTH && index.is_some());

    self.creatures.push(ImportedCreature {
      name: object.definition_name.clone(),
      immunities: section.get("immunities_sect").filter(|_| has_health).map(str::trim),
      parts,
    });
  }

  /// Writes the creatures and the definitions they name, one file for each kind.
  fn write(self, sections: &mut CreatureSections<'_>) -> Vec<DefinitionText> {
    let mut creatures: DefinitionText = DefinitionText::new("creatures/creatures.ltx");
    let mut immunities: DefinitionText = DefinitionText::new("creatures/immunities.ltx");
    let mut written: BTreeSet<&str> = BTreeSet::new();
    let mut texts: Vec<DefinitionText> = Vec::new();
    let mut names: Vec<Vec<String>> = Vec::new();

    for part in &self.parts {
      let mut text: DefinitionText = DefinitionText::new(part.path);

      names.push(part.definitions.write(&mut text));
      texts.push(text);
    }

    for creature in &self.creatures {
      let mut writer: DefinitionWriter = DefinitionWriter::new::<CreatureDefinition>();

      for ((part, names), index) in self.parts.iter().zip(&names).zip(&creature.parts) {
        if let Some(index) = index {
          writer.write(part.field, &names[*index]);
        }
      }

      if let Some(section) = creature.immunities {
        let name: String = SectionNames::get_name(section).into_owned();

        writer.write("immunities", &name);

        if written.insert(section) {
          immunities.push(&name, &HitImmunitiesImport::read(sections, section));
        }
      }

      creatures.push(&creature.name, &writer.finish());
    }

    [creatures, immunities].into_iter().chain(texts).collect()
  }
}
