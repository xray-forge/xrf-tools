use xrf_collections::BTreeSet;
use xrf_error::XrfResult;
use xrf_ltx::{Ltx, Section};
use xrf_spawn::{AlifeClass, ClsId};

use crate::import::definition_import_file::DefinitionImportFile;
use crate::import::definition_import_note::DefinitionImportNote;
use crate::import::definition_text::DefinitionText;

/// One outfit or helmet section being read, as `CCustomOutfit::Load` and `CHelmet::Load` read it.
pub(crate) struct ArmorImport<'a> {
  /// The section's name.
  name: &'a str,
  section: &'a Section,
  is_helmet: bool,
  text: &'a mut DefinitionText,
  notes: &'a mut Vec<DefinitionImportNote>,
}

impl ArmorImport<'_> {
  /// The file armour is written to, under a tree's `definitions`.
  const PATH: &'static str = "equipment/armor.ltx";

  /// The kinds of hit a definition names, but a bullet, each the start of its keys.
  const HITS: [&'static str; 8] = [
    "burn",
    "shock",
    "chemical_burn",
    "radiation",
    "telepatic",
    "wound",
    "strike",
    "explosion",
  ];

  /// Reads every outfit and helmet section of `system` in its order; none where there is none.
  ///
  /// # Errors
  ///
  /// Returns an error when a value would not read back from the file as it is.
  pub(crate) fn read_all(
    system: &Ltx,
    notes: &mut Vec<DefinitionImportNote>,
  ) -> XrfResult<Option<DefinitionImportFile>> {
    let mut text: DefinitionText = DefinitionText::default();
    let mut names: BTreeSet<String> = BTreeSet::new();

    for (name, section) in system {
      let is_helmet: bool = match section
        .get("class")
        .and_then(ClsId::from_class_name)
        .map(|class| AlifeClass::from_cls_id(&class))
      {
        Some(AlifeClass::CseAlifeItemCustomOutfit) => false,
        Some(AlifeClass::CseAlifeItemHelmet) => true,
        _ => continue,
      };

      // A name written before is told of with its item.
      if names.insert(DefinitionText::get_name(name)) {
        ArmorImport {
          name,
          section,
          is_helmet,
          text: &mut text,
          notes,
        }
        .write(system);
      }
    }

    if names.is_empty() {
      Ok(None)
    } else {
      text.into_file(Self::PATH).map(Some)
    }
  }

  /// Writes the armour, leaving out what stands at the game's default.
  fn write(&mut self, system: &Ltx) {
    let header: String = format!("armor.{}", DefinitionText::get_name(self.name));

    self.text.push_header(&header);
    self.write_bullets(system);

    let protection: Vec<(&str, f32)> = Self::HITS
      .into_iter()
      .map(|hit| (hit, self.require(self.section, &format!("{hit}_protection"), 0.0)))
      .collect();

    self.write_part(&format!("{header}.protection"), protection);

    // A helmet alone asks whether it has a condition to wear.
    if self.is_helmet && self.section.get_bool("use_condition") == Some(false) {
      return;
    }

    let wear: Option<&Section> = self.find_section(system, "immunities_sect");

    if wear.is_none() {
      self.note("immunities_sect", "names no section, so every hit wears it whole");
    }

    let wear: Vec<(&str, f32)> = Self::HITS
      .into_iter()
      .chain(["fire_wound"])
      .map(|hit| {
        (
          hit,
          wear.map_or(1.0, |wear| self.require(wear, &format!("{hit}_immunity"), 1.0)),
        )
      })
      .collect();

    self.write_part(&format!("{header}.wear"), wear);
  }

  /// Writes how it meets bullets: the bones of its `bones_koeff_protection`, a plate for each armour they have.
  fn write_bullets(&mut self, system: &Ltx) {
    let hit_fraction: f32 = self.require(self.section, "hit_fraction_actor", 1.0);

    self.text.push_field("bullets.hit_fraction", hit_fraction);

    if let Some(bones) = self.find_section(system, "bones_koeff_protection") {
      if let Some(scale) = bones.get_f32("ap_scale").filter(|scale| *scale != 1.0) {
        self.text.push_field("bullets.piercing_scale", scale);
      }

      self.write_plates(bones);
    }

    if let (Some(stopped_factor), Some(margin)) = (
      self.section.get_f32("fire_wound_param_1"),
      self.section.get_f32("fire_wound_param_2"),
    ) {
      self.text.push_field("bullets.piercing_bands.margin", margin);
      self
        .text
        .push_field("bullets.piercing_bands.stopped_factor", stopped_factor);
    }
  }

  /// Writes the armour of each bone of `bones`, leaving out bones at the default. Armour below 0 stops nothing, as
  /// none does.
  fn write_plates(&mut self, bones: &Section) {
    let default: f32 = bones.get("default").map_or(0.0, Self::parse_armor);
    let mut plates: Vec<(f32, Vec<&str>)> = Vec::new();

    if default > 0.0 {
      self.text.push_field("bullets.default_armor", default);
    }

    for (bone, line) in bones {
      if bone.contains("hit_fraction") || matches!(bone, "ap_scale" | "default") {
        continue;
      }

      let armor: f32 = Self::parse_armor(line);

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

      self.text.push_field(&format!("{plate}.bones"), covered.join(", "));
      self.text.push_field(&format!("{plate}.armor"), armor);
    }
  }

  /// Writes the part `path` heads of `numbers`, those of 0 left out; nothing where all are.
  fn write_part(&mut self, path: &str, numbers: Vec<(&str, f32)>) {
    let mut written = numbers.into_iter().filter(|(_, number)| *number != 0.0).peekable();

    if written.peek().is_some() {
      self.text.push_part(path);
    }

    for (field, number) in written {
      self.text.push_field(field, number);
    }
  }

  /// Returns the section of `system` that `key` names.
  fn find_section<'s>(&self, system: &'s Ltx, key: &str) -> Option<&'s Section> {
    system.section(self.section.get(key)?.trim())
  }

  /// Returns the number of `key` in `section`, which X-Ray requires, noting it where it is taken as `fallback`.
  fn require(&mut self, section: &Section, key: &str, fallback: f32) -> f32 {
    section.get_f32(key).unwrap_or_else(|| {
      self.note(key, &format!("is missing, so it is written as {fallback}"));

      fallback
    })
  }

  fn note(&mut self, key: &str, message: &str) {
    self.notes.push(DefinitionImportNote {
      section: String::from(self.name),
      key: Some(String::from(key)),
      message: String::from(message),
    });
  }

  /// Reads a bone line's armour, its second number, as `atof` does: a missing or unreadable one is 0, as is one below.
  fn parse_armor(line: &str) -> f32 {
    line
      .split(',')
      .nth(1)
      .and_then(|armor| armor.trim().parse::<f32>().ok())
      .unwrap_or_default()
      .max(0.0)
  }
}
