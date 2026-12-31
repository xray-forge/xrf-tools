use xrf_game_config::SectionNames;
use xrf_game_definition::DefinitionWriter;

use crate::consumable::attribute_key::AttributeKey;
use crate::consumable::consumable_effect::ConsumableEffect;
use crate::import::config_section::ConfigSection;
use crate::import::definition_import_note::DefinitionImportNote;
use crate::sound::played_sound_layer::PlayedSoundLayer;
use crate::sound::sound_definition_import::SoundDefinitionImport;

/// Import of the use of one `S_FOOD` section, read as `CEatableItem` and `CActorCondition` do.
pub(crate) struct ConsumableImport<'a> {
  /// Name of the section.
  pub(crate) name: &'a str,
  pub(crate) section: ConfigSection<'a>,
  pub(crate) sounds: &'a mut SoundDefinitionImport,
  pub(crate) notes: &'a mut Vec<DefinitionImportNote>,
}

impl ConsumableImport<'_> {
  /// Number of uses that X-Ray never decreases (`CEatableItem::UseBy`).
  const UNLIMITED_USES: i32 = 255;

  /// Writes the usage of `item` and returns its effects.
  ///
  /// A section with no uses, or whose use would do nothing, gets no usage and a note instead.
  pub(crate) fn write(&mut self, item: &mut DefinitionWriter) -> Vec<ConsumableEffect> {
    let uses: i32 = self.get_uses();

    if uses < 1 {
      self.note(None, "holds no use, so it is written as not for using");

      return Vec::new();
    }

    let effects: Vec<ConsumableEffect> = self.read_effects();
    let sound: Option<String> = self
      .section
      .get("use_sound")
      .map(str::trim)
      .filter(|sound| !sound.is_empty())
      .and_then(|sound| {
        let layer: PlayedSoundLayer<'_> = PlayedSoundLayer {
          files: vec![sound],
          volume: 1.0,
        };

        self.sounds.add(self.name, "use_sound", &[layer], self.notes)
      });

    if effects.is_empty() && sound.is_none() {
      self.note(None, "does nothing when used, so it is written as not for using");

      return Vec::new();
    }

    item.start_part("usage");

    if uses >= Self::UNLIMITED_USES {
      item.write("uses", "unlimited");
    } else {
      item.write("uses", uses);
    }

    item.write(
      "is_removed_when_spent",
      self.section.get_bool("remove_after_use") != Some(false),
    );

    if let Some(sound) = sound {
      item.write("sound", sound);
    }

    if !effects.is_empty() {
      let names: Vec<&str> = effects.iter().map(ConsumableEffect::get_name).collect();

      item.write("effects", names.join(", "));
    }

    effects
  }

  /// Returns the uses of a new item: `max_uses`, else Shadow of Chernobyl's `eat_portions_num`, else one.
  #[expect(clippy::cast_possible_truncation, reason = "a count past `i32` is held to its end")]
  fn get_uses(&self) -> i32 {
    self
      .section
      .get_f32("max_uses")
      .or_else(|| self.section.get_f32("eat_portions_num"))
      .map_or(1, |uses| uses as i32)
  }

  /// Returns the effects of a use in order: the immediate changes, then a lasting effect for each booster above 0.
  fn read_effects(&mut self) -> Vec<ConsumableEffect> {
    let name: String = SectionNames::get_name(self.name).into_owned();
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

  /// Returns the immediate changes of a use, each an attribute and the amount added, without zero amounts.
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
