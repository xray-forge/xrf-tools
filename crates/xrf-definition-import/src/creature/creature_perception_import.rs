use xrf_ltx::Section;

use crate::creature::creature_sections::CreatureSections;
use crate::creature::shared_definition::SharedDefinition;

/// What a creature section notices and remembers: a stalker's as `CSoundMemoryManager` reads it, and a monster's as
/// `CBaseMonster` does.
pub(crate) struct CreaturePerceptionImport;

impl CreaturePerceptionImport {
  pub(crate) const KIND: &'static str = "creature_perception";

  /// The key only monsters' sections hold.
  const MONSTER_KEY: &'static str = "SoundThreshold";

  /// The strength below which both make nothing of a sound, where they do not say.
  const DEFAULT_THRESHOLD: f32 = 0.05;

  /// Reads the perception of creature section `name`.
  pub(crate) fn read(sections: &mut CreatureSections<'_>, name: &str, section: &Section) -> SharedDefinition {
    let mut perception: SharedDefinition = SharedDefinition::default();

    for (field, key) in [("hits", "DynamicHitCount"), ("sounds", "DynamicSoundsCount")] {
      if let Some(count) = section.get(key).and_then(|count| count.trim().parse::<u16>().ok()) {
        perception.push_unless("memory", field, count, &32);
      }
    }

    if section.contains_key(Self::MONSTER_KEY) {
      Self::read_monster(sections, name, section, &mut perception);
    } else {
      Self::read_stalker(sections, name, section, &mut perception);
    }

    perception
  }

  fn read_monster(
    sections: &mut CreatureSections<'_>,
    name: &str,
    section: &Section,
    perception: &mut SharedDefinition,
  ) {
    Self::push_threshold(section, Self::MONSTER_KEY, perception);

    match section.get_f32("max_hear_dist") {
      Some(distance) => perception.push("hearing", "max_distance", distance),
      None => sections.note(name, "max_hear_dist", "is missing, so it hears as far as sounds carry"),
    }

    perception.push("hearing", "is_shot_whole", true);
  }

  /// Reads a stalker's factors from the section its `sound_perceive_section` names, its own by default.
  fn read_stalker(
    sections: &mut CreatureSections<'_>,
    name: &str,
    section: &Section,
    perception: &mut SharedDefinition,
  ) {
    let factors: Option<&Section> = if section.contains_key("sound_perceive_section") {
      sections.find_named(name, section, "sound_perceive_section", "sounds are not weighed")
    } else {
      Some(section)
    };

    Self::push_threshold(section, "sound_threshold", perception);

    // A weapon's stands at ten where nothing says it.
    for (field, key, fallback) in [
      ("factors.weapon", "weapon", 10.0),
      ("factors.item", "item", 1.0),
      ("factors.creature", "npc", 1.0),
      ("factors.world", "world", 1.0),
    ] {
      let factor: f32 = factors.and_then(|factors| factors.get_f32(key)).unwrap_or(fallback);

      perception.push_unless("hearing", field, factor, &1.0);
    }
  }

  fn push_threshold(section: &Section, key: &str, perception: &mut SharedDefinition) {
    let threshold: f32 = section.get_f32(key).unwrap_or(Self::DEFAULT_THRESHOLD);

    perception.push_unless("hearing", "threshold", threshold, &Self::DEFAULT_THRESHOLD);
  }
}
