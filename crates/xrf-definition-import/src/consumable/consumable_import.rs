use xrf_error::XrfResult;
use xrf_ltx::{Ltx, Section};
use xrf_spawn::ClsId;

use crate::consumable::attribute_key::AttributeKey;
use crate::consumable::consumable_effect::ConsumableEffect;
use crate::import::definition_import_file::DefinitionImportFile;
use crate::import::definition_import_note::DefinitionImportNote;
use crate::import::definition_text::DefinitionText;

/// One `S_FOOD` section being read, as `CEatableItem` and `CActorCondition` read it.
pub(crate) struct ConsumableImport<'a> {
  /// The section's name.
  name: &'a str,
  section: &'a Section,
  notes: &'a mut Vec<DefinitionImportNote>,
}

impl<'a> ConsumableImport<'a> {
  /// The file food and medicine are written to.
  const FILE: &'static str = "items/consumables.ltx";

  /// Uses X-Ray never takes from (`CEatableItem::UseBy`).
  const UNLIMITED_USES: i32 = 255;

  /// Reads every food and medicine section of `system` in its order; `None` where it has none a use does something of.
  ///
  /// # Errors
  ///
  /// Returns an error when a value would not read back from the file as it is.
  pub(crate) fn read(system: &Ltx, notes: &mut Vec<DefinitionImportNote>) -> XrfResult<Option<DefinitionImportFile>> {
    let mut text: DefinitionText = DefinitionText::default();

    for (name, section) in system {
      let is_eatable: bool = section
        .get("class")
        .and_then(ClsId::from_class_name)
        .is_some_and(|class| class == ClsId::SFood);

      if is_eatable {
        ConsumableImport { name, section, notes }.write(&mut text);
      }
    }

    if text.count_definitions() == 0 {
      return Ok(None);
    }

    Ok(Some(DefinitionImportFile {
      path: String::from(Self::FILE),
      definitions: text.count_definitions(),
      text: text.into_text()?,
    }))
  }

  /// Writes the item's usage and then its effects; nothing for a section whose use would do nothing.
  fn write(&mut self, text: &mut DefinitionText) {
    let uses: i32 = self.get_uses();

    if uses < 1 {
      self.note(None, "holds no use, so it is left out");

      return;
    }

    let effects: Vec<ConsumableEffect> = self.read_effects();
    let sound: Option<&str> = self
      .section
      .get("use_sound")
      .map(str::trim)
      .filter(|sound| !sound.is_empty());

    if effects.is_empty() && sound.is_none() {
      self.note(None, "does nothing when used, so it is left out");

      return;
    }

    text.push_header(&format!("item.{}.usage", DefinitionText::get_name(self.name)));

    if uses >= Self::UNLIMITED_USES {
      text.push_field("uses", "unlimited");
    } else if uses > 1 {
      text.push_field("uses", uses);
    }

    if self.section.get_bool("remove_after_use") == Some(false) {
      text.push_field("is_removed_when_spent", false);
    }

    if let Some(sound) = sound {
      text.push_field("sound", sound);
    }

    if !effects.is_empty() {
      let names: Vec<&str> = effects.iter().map(ConsumableEffect::get_name).collect();

      text.push_field("effects", names.join(", "));
    }

    for effect in &effects {
      effect.write(text);
    }
  }

  /// Returns the uses a new item holds: `max_uses`, else Shadow of Chernobyl's `eat_portions_num`, else one.
  #[expect(clippy::cast_possible_truncation, reason = "a count past `i32` is held to its end")]
  fn get_uses(&self) -> i32 {
    self
      .section
      .get_f32("max_uses")
      .or_else(|| self.section.get_f32("eat_portions_num"))
      .map_or(1, |uses| uses as i32)
  }

  /// Returns what a use puts on in order: its changes made at once, then a lasting effect for each booster above 0.
  fn read_effects(&mut self) -> Vec<ConsumableEffect> {
    let name: String = DefinitionText::get_name(self.name);
    let changes: Vec<(&'static str, f32)> = self.read_changes();
    let seconds: f32 = self.section.get_f32("boost_time").unwrap_or(0.0);
    let mut effects: Vec<ConsumableEffect> = Vec::new();

    if !changes.is_empty() {
      effects.push(ConsumableEffect::Instant {
        name: name.clone(),
        changes,
      });
    }

    for booster in &AttributeKey::BOOSTERS {
      let value: f32 = self.section.get_f32(booster.key).unwrap_or(0.0);

      if value <= 0.0 {
        continue;
      }

      if seconds > 0.0 {
        effects.push(ConsumableEffect::of_booster(&name, booster, value, seconds));
      } else {
        self.note(Some(booster.key), "has no `boost_time` to last, so it is left out");
      }
    }

    effects
  }

  /// Returns the attributes a use changes at once with what is added to each, those changed by nothing left out.
  fn read_changes(&mut self) -> Vec<(&'static str, f32)> {
    if self.section.get_f32("eat_max_power").is_some_and(|power| power != 0.0) {
      self.note(Some("eat_max_power"), "the game has no maximum stamina to raise yet");
    }

    if self.section.get_f32("apply_time_sec").is_some_and(|time| time >= 0.0) {
      self.note(
        Some("apply_time_sec"),
        "the game makes a use's changes at once, not over time",
      );
    }

    AttributeKey::INFLUENCES
      .iter()
      .filter_map(|influence| {
        let value: f32 = self.section.get_f32(influence.key)?;
        let value: f32 = if influence.key == AttributeKey::WOUNDS {
          value.clamp(0.0, 1.0)
        } else {
          value
        };

        (value != 0.0).then(|| (influence.attribute, influence.get_amount(value)))
      })
      .collect()
  }

  fn note(&mut self, key: Option<&str>, message: &str) {
    self.notes.push(DefinitionImportNote {
      section: String::from(self.name),
      key: key.map(String::from),
      message: String::from(message),
    });
  }
}
