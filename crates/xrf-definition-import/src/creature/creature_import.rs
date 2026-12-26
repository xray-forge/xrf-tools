use xrf_collections::BTreeSet;
use xrf_error::XrfResult;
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
use crate::creature::shared_definition::SharedDefinition;
use crate::creature::shared_definitions::SharedDefinitions;
use crate::import::definition_import_file::DefinitionImportFile;
use crate::import::definition_import_note::DefinitionImportNote;
use crate::import::definition_text::DefinitionText;

/// Every creature section being read, with the definitions they share.
pub(crate) struct CreatureImport<'a> {
  creatures: Vec<ImportedCreature<'a>>,
  /// What creatures are made of, in the order it is written.
  parts: Vec<CreaturePart>,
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

    if import.creatures.is_empty() {
      Ok(Vec::new())
    } else {
      import.write(&mut sections)
    }
  }

  /// Lists what creatures are made of, with how each part is read.
  fn list_parts() -> Vec<CreaturePart> {
    let create = |field: &'static str, kind: &'static str, path: &'static str, read: CreaturePartReader| CreaturePart {
      field,
      kind,
      path,
      read,
      definitions: SharedDefinitions::default(),
    };

    vec![
      create(
        "health",
        CreatureHealthImport::KIND,
        "creatures/health.ltx",
        CreatureHealthImport::read,
      ),
      create(
        "body",
        CreatureBodyImport::KIND,
        "creatures/bodies.ltx",
        |sections, name, section, _| CreatureBodyImport::read(sections, name, section),
      ),
      create(
        "perception",
        CreaturePerceptionImport::KIND,
        "creatures/perception.ltx",
        // The player notices for itself.
        |sections, name, section, class| {
          (*class != AlifeClass::SeActor).then(|| CreaturePerceptionImport::read(sections, name, section))
        },
      ),
      create(
        "stagger",
        CreatureStaggerImport::KIND,
        "creatures/staggers.ltx",
        |sections, name, section, _| CreatureStaggerImport::read(sections, name, section),
      ),
      create(
        "attack",
        CreatureAttackImport::KIND,
        "creatures/attacks.ltx",
        |sections, name, section, _| CreatureAttackImport::read(sections, name, section),
      ),
      create(
        "locomotion",
        CreatureLocomotionImport::KIND,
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
        let definition: SharedDefinition = (part.read)(sections, section_name, section, class)?;

        Some(part.definitions.add(&name, definition, shared_name.as_deref()))
      })
      .collect();
    let has_health: bool = self
      .parts
      .iter()
      .zip(&parts)
      .any(|(part, index)| part.kind == CreatureHealthImport::KIND && index.is_some());

    self.creatures.push(ImportedCreature {
      name,
      immunities: section.get("immunities_sect").filter(|_| has_health).map(str::trim),
      parts,
    });
  }

  /// Writes the creatures and what they name, each kind in a file of its own.
  fn write(self, sections: &mut CreatureSections<'_>) -> XrfResult<Vec<DefinitionImportFile>> {
    let mut creatures: DefinitionText = DefinitionText::default();
    let mut immunities: DefinitionText = DefinitionText::default();
    let mut written: BTreeSet<&str> = BTreeSet::new();
    let mut texts: Vec<(DefinitionText, &str)> = Vec::new();
    let mut names: Vec<Vec<String>> = Vec::new();

    for part in &self.parts {
      let mut text: DefinitionText = DefinitionText::default();

      names.push(part.definitions.write(part.kind, &mut text));
      texts.push((text, part.path));
    }

    for creature in &self.creatures {
      creatures.push_header(&format!("creature.{}", creature.name));

      for ((part, names), index) in self.parts.iter().zip(&names).zip(&creature.parts) {
        if let Some(index) = index {
          creatures.push_field(part.field, &names[*index]);
        }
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
    }

    [
      (creatures, "creatures/creatures.ltx"),
      (immunities, "creatures/immunities.ltx"),
    ]
    .into_iter()
    .chain(texts)
    .filter(|(text, _)| !text.is_empty())
    .map(|(text, path)| text.into_file(path))
    .collect()
  }
}
