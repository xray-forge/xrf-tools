use std::borrow::Cow;

use xray_spawn::{AlifeClass, ClsId};
use xrf_collections::BTreeSet;
use xrf_game_config::SectionNames;
use xrf_game_definition::{DefinitionWriter, WrittenDefinition};
use xrf_game_state::CreatureDefinition;
use xrf_ltx::fold_section_name;

use crate::creature::creature_attack_import::CreatureAttackImport;
use crate::creature::creature_body_import::CreatureBodyImport;
use crate::creature::creature_health_import::CreatureHealthImport;
use crate::creature::creature_inventory_import::CreatureInventoryImport;
use crate::creature::creature_loadout_import::CreatureLoadoutImport;
use crate::creature::creature_locomotion_import::CreatureLocomotionImport;
use crate::creature::creature_part::CreaturePart;
use crate::creature::creature_perception_import::CreaturePerceptionImport;
use crate::creature::creature_sections::CreatureSections;
use crate::creature::creature_stagger_import::CreatureStaggerImport;
use crate::creature::creature_type_import::CreatureTypeImport;
use crate::creature::hit_immunities_import::HitImmunitiesImport;
use crate::creature::imported_creature::ImportedCreature;
use crate::difficulty::difficulty_import::DifficultyImport;
use crate::entity::imported_references::ImportedReferences;
use crate::import::config_reader::ConfigReader;
use crate::import::config_section::ConfigSection;
use crate::import::definition_import_note::DefinitionImportNote;
use crate::import::definition_text::DefinitionText;
use crate::import::object_section::ObjectSection;
use crate::import::object_sections::ObjectSections;
use crate::relation::relation_import::RelationImport;
use crate::slot::slot_import::SlotImport;
use crate::visual::creature_visual_import::CreatureVisualImport;

/// Import of every creature section, with the definitions creatures share.
pub(crate) struct CreatureImport<'a> {
  creatures: Vec<ImportedCreature<'a>>,
  relations: &'a RelationImport,
  /// Parts of creatures and of their entities, in the order they are written.
  parts: Vec<CreaturePart<'a>>,
}

impl<'a> CreatureImport<'a> {
  const HEALTH: &'static str = "health";

  /// Keys the game reads of a creature's config itself: its look, its character, what it carries, its script and how it
  /// falls dead.
  const CONFIG_KEYS: [&'static str; 4] = ["character_profile", "custom_data", "random_death_animations", "visual"];

  /// Keys the game reads of the actor's config itself: how it walks and how steady it holds a weapon.
  const ACTOR_KEYS: [&'static str; 23] = [
    "air_control_param",
    "camera_height_factor",
    "climb_coef",
    "crouch_coef",
    "disp_accel_factor",
    "disp_aim",
    "disp_base",
    "disp_crouch_factor",
    "disp_crouch_no_acc_factor",
    "disp_vel_factor",
    "jump_speed",
    "ph_box1_size",
    "ph_box2_size",
    "ph_crash_speed_max",
    "ph_crash_speed_min",
    "run_back_coef",
    "run_coef",
    "run_strafe_coef",
    "sprint_koef",
    "sprint_strafe_coef",
    "walk_accel",
    "walk_back_coef",
    "walk_strafe_coef",
  ];

  /// Reads every section of `config` whose class makes a creature. Sections with an equal part share its definition.
  /// Each creature is added to `references`, with its inventory and loadout. The immunities that `visuals` name are
  /// written with those of creatures, and `relations` have their species.
  pub(crate) fn read_all(
    config: &'a ConfigReader<'a>,
    visuals: &CreatureVisualImport<'a>,
    slots: &'a SlotImport,
    relations: &'a RelationImport,
    references: &mut ImportedReferences,
    notes: &'a mut Vec<DefinitionImportNote>,
  ) -> Vec<DefinitionText> {
    Self::note_traders(config, notes);

    let objects: ObjectSections<'a> =
      ObjectSections::read(config, |class| CreatureTypeImport::read(class).is_some(), notes);
    let mut sections: CreatureSections<'a> = CreatureSections::new(config, notes);
    let mut import: Self = Self {
      creatures: Vec::new(),
      relations,
      parts: Self::list_parts(slots),
    };

    for object in objects.iter() {
      import.read(&mut sections, object);
    }

    import.write(&mut sections, visuals, references)
  }

  /// Notes each section of X-Ray's own trader class, which no creature type stands for.
  fn note_traders(config: &ConfigReader<'_>, notes: &mut Vec<DefinitionImportNote>) {
    for (name, section) in config.get_system() {
      let is_trader: bool = section
        .get("class")
        .and_then(|class| ClsId::from_class_name(class.trim()))
        .is_some_and(|class| AlifeClass::from_cls_id(&class) == AlifeClass::CseAlifeTrader);

      if is_trader {
        notes.push(DefinitionImportNote::of_section(
          name,
          "has X-Ray's trader class, so no creature is written; give it a stalker's class",
        ));
      }
    }
  }

  /// Lists the parts of creatures and of their entities, each with its reader.
  fn list_parts(slots: &'a SlotImport) -> Vec<CreaturePart<'a>> {
    vec![
      CreaturePart::of_creature(Self::HEALTH, "creatures/health.ltx", CreatureHealthImport::read),
      CreaturePart::of_creature("body", "creatures/bodies.ltx", |sections, name, section, _| {
        CreatureBodyImport::read(sections, name, section)
      }),
      CreaturePart::of_creature(
        "perception",
        "creatures/perception.ltx",
        // The player perceives for itself.
        |sections, name, section, class| {
          (*class != AlifeClass::SeActor).then(|| CreaturePerceptionImport::read(sections, name, section))
        },
      ),
      CreaturePart::of_creature("stagger", "creatures/staggers.ltx", |sections, name, section, _| {
        CreatureStaggerImport::read(sections, name, section)
      }),
      CreaturePart::of_creature("attack", "creatures/attacks.ltx", |sections, name, section, _| {
        CreatureAttackImport::read(sections, name, section)
      }),
      CreaturePart::of_creature(
        "locomotion",
        "creatures/locomotion.ltx",
        |sections, name, section, _| CreatureLocomotionImport::read(sections, name, section),
      ),
      CreaturePart::of_entity(
        "inventory",
        "creatures/inventories.ltx",
        |sections, _, section, class| CreatureInventoryImport::read(sections, section, class, slots),
      ),
      CreaturePart::of_entity("loadout", "creatures/loadouts.ltx", CreatureLoadoutImport::read),
    ]
  }

  /// Reads one creature. Its shared definitions take the name of its health, or else its own.
  fn read(&mut self, sections: &mut CreatureSections<'a>, object: &ObjectSection<'a>) {
    let Some(r#type) = CreatureTypeImport::read(&object.alife_class) else {
      return;
    };
    let section: ConfigSection<'a> = object.section;

    section.skip(&Self::CONFIG_KEYS);

    if object.alife_class == AlifeClass::SeActor {
      section.skip(&Self::ACTOR_KEYS);
    }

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

    // Each difficulty gives the player its immunities, over those the actor names (`CActor::OnDifficultyChanged`).
    let is_immune_by_difficulty: bool = r#type == "actor" && DifficultyImport::has_immunities(sections);

    let species: Option<&str> = self.relations.read_species(section).unwrap_or_else(|reason| {
      sections.note(object.name, "species", &reason);

      None
    });

    self.creatures.push(ImportedCreature {
      name: object.definition_name.clone(),
      r#type,
      species,
      immunities: section
        .get("immunities_sect")
        .filter(|_| has_health && !is_immune_by_difficulty)
        .map(str::trim),
      parts,
    });
  }

  /// Writes the creatures and the definitions that they and their entities name, one file for each kind.
  fn write(
    self,
    sections: &mut CreatureSections<'_>,
    visuals: &CreatureVisualImport<'_>,
    references: &mut ImportedReferences,
  ) -> Vec<DefinitionText> {
    let mut creatures: DefinitionText = DefinitionText::new("creatures/creatures.ltx");
    let mut immunities: DefinitionText = DefinitionText::new("creatures/immunities.ltx");
    let mut written: BTreeSet<Cow<'_, str>> = BTreeSet::new();
    let mut texts: Vec<DefinitionText> = Vec::new();
    let mut names: Vec<Vec<String>> = Vec::new();

    for part in &self.parts {
      let mut text: DefinitionText = DefinitionText::new(part.path);

      names.push(part.definitions.write(&mut text));
      texts.push(text);
    }

    for creature in &self.creatures {
      let mut writer: DefinitionWriter = DefinitionWriter::new::<CreatureDefinition>();

      references.add(&creature.name, "creature", &creature.name);
      writer.write("type", creature.r#type);

      if let Some(species) = creature.species {
        writer.write("species", species);
      }

      for ((part, names), index) in self.parts.iter().zip(&names).zip(&creature.parts) {
        match index {
          Some(index) if part.is_of_entity => references.add(&creature.name, part.field, &names[*index]),
          Some(index) => writer.write(part.field, &names[*index]),
          None => {}
        }
      }

      if let Some(section) = creature.immunities {
        writer.write("immunities", SectionNames::get_name(section));
      }

      creatures.push(&creature.name, &writer.finish());
    }

    for section in self
      .creatures
      .iter()
      .filter_map(|creature| creature.immunities)
      .chain(visuals.list_immunities())
    {
      if written.insert(fold_section_name(section)) {
        immunities.push(
          &SectionNames::get_name(section),
          &HitImmunitiesImport::read(sections, section),
        );
      }
    }

    [creatures, immunities].into_iter().chain(texts).collect()
  }
}
