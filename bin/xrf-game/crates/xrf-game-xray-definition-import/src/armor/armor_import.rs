use xray_spawn::AlifeClass;
use xrf_game_definition::{DefinitionWriter, WrittenDefinition};
use xrf_game_health::ArmorDefinition;

use crate::damage::hit_type::HitType;
use crate::entity::imported_references::ImportedReferences;
use crate::import::config_reader::ConfigReader;
use crate::import::config_section::ConfigSection;
use crate::import::definition_import_note::DefinitionImportNote;
use crate::import::definition_text::DefinitionText;
use crate::import::object_section::ObjectSection;
use crate::import::object_sections::ObjectSections;

/// Import of one outfit or helmet section, read as `CCustomOutfit::Load` and `CHelmet::Load` do.
pub(crate) struct ArmorImport<'a> {
  /// Name of the section.
  name: &'a str,
  section: ConfigSection<'a>,
  is_helmet: bool,
  armor: DefinitionWriter,
  notes: &'a mut Vec<DefinitionImportNote>,
}

impl ArmorImport<'_> {
  /// File for armour, under a tree's `definitions`.
  const PATH: &'static str = "equipment/armor.ltx";

  /// Reads every outfit and helmet of `items`, and adds each to `references`.
  pub(crate) fn read_all(
    config: &ConfigReader<'_>,
    items: &ObjectSections<'_>,
    references: &mut ImportedReferences,
    notes: &mut Vec<DefinitionImportNote>,
  ) -> DefinitionText {
    let mut text: DefinitionText = DefinitionText::new(Self::PATH);

    for ObjectSection {
      name,
      definition_name,
      section,
      alife_class,
      ..
    } in items.iter()
    {
      let is_helmet: bool = match alife_class {
        AlifeClass::CseAlifeItemCustomOutfit => false,
        AlifeClass::CseAlifeItemHelmet => true,
        _ => continue,
      };
      let armor: WrittenDefinition = ArmorImport {
        name,
        section: *section,
        is_helmet,
        armor: DefinitionWriter::new::<ArmorDefinition>(),
        notes,
      }
      .read(config);

      references.add(definition_name, "armor", definition_name);
      text.push(definition_name, &armor);
    }

    text
  }

  /// Reads the armour of the section.
  fn read(mut self, config: &ConfigReader<'_>) -> WrittenDefinition {
    self.write_bullets(config);
    self.armor.start_part("protection");

    for HitType { key, damage_type } in HitType::ALL {
      if damage_type == HitType::BULLET.damage_type {
        continue;
      }

      let protection: f32 = self.require(self.section, &format!("{key}_protection"), 0.0);

      self.write_value(damage_type, protection);
    }

    // Only helmets have a `use_condition` key.
    if !self.is_helmet || self.section.get_bool("use_condition") != Some(false) {
      self.write_wear(config);
    }

    self.armor.finish()
  }

  /// Writes the wear from each hit type.
  fn write_wear(&mut self, config: &ConfigReader<'_>) {
    let wear: Option<ConfigSection<'_>> = self.find_section(config, "immunities_sect");

    if wear.is_none() {
      self.note("immunities_sect", "names no section, so every hit wears it whole");
    }

    self.armor.start_part("wear");

    for HitType { key, damage_type } in HitType::ALL {
      let factor: f32 = wear.map_or(1.0, |wear| self.require(wear, &format!("{key}_immunity"), 1.0));

      self.write_value(damage_type, factor);
    }
  }

  /// Writes the `value` of `damage_type` into the current part, unless it is 0, the value of a type left out.
  fn write_value(&mut self, damage_type: &str, value: f32) {
    if value != 0.0 {
      self.armor.write(damage_type, value);
    }
  }

  /// Writes the protection against bullets: the bones of `bones_koeff_protection`, one plate for each armour value.
  fn write_bullets(&mut self, config: &ConfigReader<'_>) {
    let hit_fraction: f32 = self.require(self.section, "hit_fraction_actor", 1.0);

    self.armor.write("bullets.hit_fraction", hit_fraction);

    if let Some(bones) = self.find_section(config, "bones_koeff_protection") {
      self
        .armor
        .write("bullets.piercing_scale", bones.get_f32("ap_scale").unwrap_or(1.0));
      self.write_plates(bones);
    }

    if let (Some(stopped_factor), Some(margin)) = (
      self.section.get_f32("fire_wound_param_1"),
      self.section.get_f32("fire_wound_param_2"),
    ) {
      self.armor.write("bullets.piercing_bands.margin", margin);
      self
        .armor
        .write("bullets.piercing_bands.stopped_factor", stopped_factor);
    }
  }

  /// Writes the armour of each bone of `bones`, leaving out bones at the default. Armour below 0 counts as none.
  fn write_plates(&mut self, bones: ConfigSection<'_>) {
    let default: f32 = bones.get("default").map_or(0.0, Self::parse_armor);
    let mut plates: Vec<(f32, Vec<&str>)> = Vec::new();

    self.armor.write("bullets.default_armor", default);

    for bone in bones.list_keys() {
      // A line of another key is left unread, so it is noted.
      if bone.contains("hit_fraction") || matches!(bone, "ap_scale" | "default") {
        continue;
      }

      let armor: f32 = bones.get(bone).map_or(0.0, Self::parse_armor);

      if armor == default {
        continue;
      }

      match plates.iter_mut().find(|(plate, _)| *plate == armor) {
        Some((_, covered)) => covered.push(bone),
        None => plates.push((armor, vec![bone])),
      }
    }

    for (index, (armor, covered)) in plates.into_iter().enumerate() {
      let plate: String = format!("bullets.plates.{}", index + 1);

      self.armor.write(&format!("{plate}.bones"), covered.join(", "));
      self.armor.write(&format!("{plate}.armor"), armor);
    }
  }

  /// Returns the section that `key` names.
  fn find_section<'s>(&self, config: &'s ConfigReader<'s>, key: &str) -> Option<ConfigSection<'s>> {
    config.find(self.section.get(key)?.trim())
  }

  /// Returns the number of `key` in `section`, or `fallback` with a note. X-Ray requires the key.
  fn require(&mut self, section: ConfigSection<'_>, key: &str, fallback: f32) -> f32 {
    section.get_f32(key).unwrap_or_else(|| {
      self.note(key, &format!("is missing, so it is written as {fallback}"));

      fallback
    })
  }

  fn note(&mut self, key: &str, message: &str) {
    self.notes.push(DefinitionImportNote::of_key(self.name, key, message));
  }

  /// Parses a bone line's armour, its second number. A missing, unreadable or negative one is 0.
  fn parse_armor(line: &str) -> f32 {
    line
      .split(',')
      .nth(1)
      .and_then(|armor| armor.trim().parse::<f32>().ok())
      .unwrap_or_default()
      .max(0.0)
  }
}
