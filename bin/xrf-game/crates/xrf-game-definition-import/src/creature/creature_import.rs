use xrf_collections::BTreeSet;
use xrf_game_definition::{DefinitionWriter, WrittenDefinition};
use xrf_game_state::CreatureDefinition;
use xrf_ltx::Ltx;
use xrf_spawn::{AlifeClass, ClsId};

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

/// Every creature section being read, with the definitions they share.
pub(crate) struct CreatureImport<'a> {
  creatures: Vec<ImportedCreature<'a>>,
  /// What creatures are made of, in the order it is written.
  parts: Vec<CreaturePart>,
}

impl<'a> CreatureImport<'a> {
  const HEALTH: &'static str = "health";

  /// Reads every section of `system` whose class makes a creature. Sections alike in a part share its definition.
  pub(crate) fn read_all(system: &'a Ltx, notes: &'a mut Vec<DefinitionImportNote>) -> Vec<DefinitionText> {
    let mut sections: CreatureSections<'a> = CreatureSections::new(system, notes);
    let mut names: BTreeSet<String> = BTreeSet::new();
    let mut import: Self = Self {
      creatures: Vec::new(),
      parts: Self::list_parts(),
    };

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

    import.write(&mut sections)
  }

  /// Lists what creatures are made of, with how each part is read.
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
        // The player notices for itself.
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

  /// Reads creature section `section_name` of `class`. What it shares takes the name of its health, or its own.
  fn read(&mut self, sections: &mut CreatureSections<'a>, section_name: &str, class: &AlifeClass) {
    let Some(section) = sections.get(section_name) else {
      return;
    };
    let name: String = DefinitionText::get_name(section_name);
    let shared_name: Option<String> = CreatureHealthImport::get_name(section);
    let parts: Vec<Option<usize>> = self
      .parts
      .iter_mut()
      .map(|part| {
        let definition: WrittenDefinition = (part.read)(sections, section_name, section, class)?;

        Some(part.definitions.add(&name, definition, shared_name.as_deref()))
      })
      .collect();
    let has_health: bool = self
      .parts
      .iter()
      .zip(&parts)
      .any(|(part, index)| part.field == Self::HEALTH && index.is_some());

    self.creatures.push(ImportedCreature {
      name,
      immunities: section.get("immunities_sect").filter(|_| has_health).map(str::trim),
      parts,
    });
  }

  /// Writes the creatures and what they name, each kind in a file of its own.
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
        let name: String = DefinitionText::get_name(section);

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
