use std::cmp::Reverse;

use xrf_collections::BTreeSet;
use xrf_error::XrfResult;
use xrf_ltx::{Ltx, Section};
use xrf_spawn::{AlifeClass, ClsId};

use crate::creature::creature_health_group::CreatureHealthGroup;
use crate::creature::creature_health_text::CreatureHealthText;
use crate::creature::imported_creature::ImportedCreature;
use crate::import::definition_import_file::DefinitionImportFile;
use crate::import::definition_import_note::DefinitionImportNote;
use crate::import::definition_text::DefinitionText;

/// Every creature section being read, as `CEntityAlive::Load` and `CEntityCondition::LoadCondition` read one.
pub(crate) struct CreatureImport<'a> {
  system: &'a Ltx,
  notes: &'a mut Vec<DefinitionImportNote>,
  /// The keys already noted, as many creatures share a section.
  noted: BTreeSet<(String, String)>,
}

impl<'a> CreatureImport<'a> {
  /// The files creatures, their healths and their immunities are written to, under a tree's `definitions`.
  const CREATURES_PATH: &'static str = "creatures/creatures.ltx";
  const HEALTH_PATH: &'static str = "creatures/health.ltx";
  const IMMUNITIES_PATH: &'static str = "creatures/immunities.ltx";

  /// The kinds of hit immunities name.
  const HITS: [&'static str; 9] = [
    "burn",
    "shock",
    "chemical_burn",
    "radiation",
    "telepatic",
    "wound",
    "fire_wound",
    "strike",
    "explosion",
  ];

  /// Reads every living creature of `system`: a section naming an `immunities_sect`, whose condition section holds the
  /// `health_hit_part` a condition requires. Sections alike share one health; none gives no file.
  ///
  /// # Errors
  ///
  /// Returns an error when a value would not read back from the file as it is.
  pub(crate) fn read_all(
    system: &'a Ltx,
    notes: &'a mut Vec<DefinitionImportNote>,
  ) -> XrfResult<Vec<DefinitionImportFile>> {
    let mut import: Self = Self {
      system,
      notes,
      noted: BTreeSet::new(),
    };
    let mut names: BTreeSet<String> = BTreeSet::new();
    let mut groups: Vec<CreatureHealthGroup<'_>> = Vec::new();
    let mut creatures: Vec<ImportedCreature<'_>> = Vec::new();

    for (section_name, section) in system {
      let Some(immunities) = section.get("immunities_sect").map(str::trim) else {
        continue;
      };
      let Some(health) = import.read_health(section_name, section) else {
        continue;
      };
      let name: String = DefinitionText::get_name(section_name);

      if !names.insert(name.clone()) {
        continue;
      }

      let index: usize = groups
        .iter()
        .position(|group| group.health == health)
        .unwrap_or_else(|| {
          groups.push(CreatureHealthGroup {
            health,
            first: section_name,
            damage: section.get("damage").map(str::trim),
            creatures: 0,
          });

          groups.len() - 1
        });

      groups[index].creatures += 1;
      creatures.push(ImportedCreature {
        name,
        health: index,
        immunities,
      });
    }

    if creatures.is_empty() {
      Ok(Vec::new())
    } else {
      import.write(&groups, &creatures)
    }
  }

  /// Writes `creatures`, the healths of `groups` they have and the immunities they name, each in a file of its own.
  fn write(
    &mut self,
    groups: &[CreatureHealthGroup<'_>],
    creatures: &[ImportedCreature<'_>],
  ) -> XrfResult<Vec<DefinitionImportFile>> {
    let health_names: Vec<String> = Self::name_healths(groups);
    let mut creature_text: DefinitionText = DefinitionText::default();
    let mut health_text: DefinitionText = DefinitionText::default();
    let mut immunity_text: DefinitionText = DefinitionText::default();
    let mut written: BTreeSet<&str> = BTreeSet::new();

    for (group, name) in groups.iter().zip(&health_names) {
      group.health.write(name, &mut health_text);
    }

    for creature in creatures {
      creature_text.push_header(&format!("creature.{}", creature.name));
      creature_text.push_field("health", &health_names[creature.health]);
      creature_text.push_field("immunities", DefinitionText::get_name(creature.immunities));

      if written.insert(creature.immunities) {
        self.write_immunities(creature.immunities, &mut immunity_text);
      }
    }

    Ok(vec![
      creature_text.into_file(Self::CREATURES_PATH)?,
      health_text.into_file(Self::HEALTH_PATH)?,
      immunity_text.into_file(Self::IMMUNITIES_PATH)?,
    ])
  }

  /// Reads the health of creature section `name`; `None` where its condition section is no living creature's.
  fn read_health(&mut self, name: &str, section: &Section) -> Option<CreatureHealthText> {
    let condition_name: &str = section.get("condition_sect").map_or(name, str::trim);
    let Some(condition) = self.system.section(condition_name) else {
      self.note(
        name,
        "condition_sect",
        &format!("names [{condition_name}], which is missing, so nothing harms it"),
      );

      return None;
    };
    let class: Option<ClsId> = section
      .get("class")
      .and_then(|class| ClsId::from_class_name(class.trim()));
    let mut health: CreatureHealthText = CreatureHealthText::default();

    condition.get("health_hit_part")?;

    for (field, key, fallback) in [
      ("health_share", "health_hit_part", 1.0),
      ("stamina_share", "power_hit_part", 0.5),
      ("bleeding_rate", "bleeding_v", 0.0),
      ("wound_healing_rate", "wound_incarnation_v", 0.0),
      ("min_wound_size", "min_wound_size", 0.0),
      ("radiation_rate", "radiation_v", 0.0),
      ("radiation_health_rate", "radiation_health_v", 0.0),
    ] {
      let value: f32 = self.require(condition_name, condition, key, fallback);

      if value != fallback {
        health.push_condition(field, value);
      }
    }

    for (field, key, scale, fallback) in [
      ("killing_hit_threshold", "killing_hit_treshold", 1.0, 0.0),
      ("last_chance_health", "last_chance_health", 1.0, 0.0),
      // Milliseconds become seconds.
      ("invulnerable_time", "invulnerable_time", 1000.0, 0.0),
      ("bleeding_factor", "bleed_speed_k", 1.0, 1.0),
      ("health_restore_rate", "health_restore_v", 1.0, 0.0),
    ] {
      if let Some(value) = condition
        .get_f32(key)
        .map(|value| value / scale)
        .filter(|value| *value != fallback)
      {
        health.push_condition(field, value);
      }
    }

    // X-Ray reads hunger and the limp for the actor alone, though other conditions hold their keys too.
    if class == Some(ClsId::SActor) {
      let health_rate: f32 = self.require(condition_name, condition, "satiety_health_v", 0.0);
      let critical: f32 = self.require(condition_name, condition, "satiety_critical", 0.0);

      health.push_condition("hunger.health_rate", health_rate);
      health.push_condition("hunger.critical", critical.clamp(0.0, 1.0));

      if let (Some(begin), Some(end)) = (
        condition.get_f32("limping_health_begin"),
        condition.get_f32("limping_health_end"),
      ) {
        health.push_condition("limp.begin", begin);
        health.push_condition("limp.end", end);
      }
    }

    if let Some(bones) = self.find_section(name, section, "damage") {
      health.push_bones(bones);
    }

    if class.is_some_and(|class| AlifeClass::from_cls_id(&class) == AlifeClass::SeMonster) {
      let hide: Option<&Section> = self.find_section(name, section, "protections_sect");
      let read = |key: &str, fallback: f32| -> f32 { hide.and_then(|hide| hide.get_f32(key)).unwrap_or(fallback) };

      health.push_skin(read("skin_armor", 0.0), read("hit_fraction_monster", 0.1));
    }

    Some(health)
  }

  /// Names the health of each of `groups`: by the `damage` section it is shared by, the one most creatures have taking
  /// the name, and else by its first creature.
  fn name_healths(groups: &[CreatureHealthGroup<'_>]) -> Vec<String> {
    let mut order: Vec<usize> = (0..groups.len()).collect();
    let mut names: Vec<String> = vec![String::new(); groups.len()];
    let mut taken: BTreeSet<String> = BTreeSet::new();

    order.sort_by_key(|index| Reverse(groups[*index].creatures));

    for index in order {
      let group: &CreatureHealthGroup<'_> = &groups[index];
      let mut name: String = group
        .get_shared_name()
        .filter(|name| !taken.contains(name))
        .unwrap_or_else(|| DefinitionText::get_name(group.first));

      while !taken.insert(name.clone()) {
        name.push_str("_health");
      }

      names[index] = name;
    }

    names
  }

  /// Writes the immunities section `name`, a kind of hit taken whole left out.
  fn write_immunities(&mut self, name: &str, text: &mut DefinitionText) {
    text.push_header(&format!("hit_immunities.{}", DefinitionText::get_name(name)));

    let Some(section) = self.system.section(name) else {
      self.notes.push(DefinitionImportNote::of_section(
        name,
        "is missing, so creatures naming it take every hit whole",
      ));

      return;
    };

    for hit in Self::HITS {
      let factor: f32 = self.require(name, section, &format!("{hit}_immunity"), 1.0);

      if factor != 1.0 {
        text.push_field(hit, factor);
      }
    }
  }

  /// Returns the section `key` of creature section `name` names, noting one that is missing.
  fn find_section(&mut self, name: &str, section: &Section, key: &str) -> Option<&'a Section> {
    let target: &str = section.get(key)?.trim();
    let found: Option<&'a Section> = self.system.section(target);

    if found.is_none() {
      self.note(
        name,
        key,
        &format!("names [{target}], which is missing, so it is left out"),
      );
    }

    found
  }

  /// Returns the number of `key` in `section`, named `name`, which X-Ray requires, noting it where it is taken as
  /// `fallback`.
  fn require(&mut self, name: &str, section: &Section, key: &str, fallback: f32) -> f32 {
    section.get_f32(key).unwrap_or_else(|| {
      self.note(name, key, &format!("is missing, so it is written as {fallback}"));

      fallback
    })
  }

  /// Notes `key` of section `name` once, however many creatures share it.
  fn note(&mut self, name: &str, key: &str, message: &str) {
    if self.noted.insert((String::from(name), String::from(key))) {
      self.notes.push(DefinitionImportNote::of_key(name, key, message));
    }
  }
}
