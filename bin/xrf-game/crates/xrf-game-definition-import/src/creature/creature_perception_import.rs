use xrf_game_behaviour::CreaturePerceptionDefinition;
use xrf_game_definition::{DefinitionWriter, WrittenDefinition};
use xrf_ltx::Section;

use crate::creature::creature_sections::CreatureSections;

/// What a creature section notices and remembers: a stalker's as `CSoundMemoryManager` reads it, and a monster's as
/// `CBaseMonster` does.
pub(crate) struct CreaturePerceptionImport;

impl CreaturePerceptionImport {
  /// The key only monsters' sections hold.
  const MONSTER_KEY: &'static str = "SoundThreshold";

  /// How many hits, and how many sounds, both remember where they do not say.
  const DEFAULT_MEMORY: u16 = 32;

  /// The strength below which both make nothing of a sound, where they do not say.
  const DEFAULT_THRESHOLD: f32 = 0.05;

  /// Reads the perception of creature section `name`.
  pub(crate) fn read(sections: &mut CreatureSections<'_>, name: &str, section: &Section) -> WrittenDefinition {
    let mut perception: DefinitionWriter = DefinitionWriter::new::<CreaturePerceptionDefinition>();

    perception.start_part("memory");

    for (field, key) in [("hits", "DynamicHitCount"), ("sounds", "DynamicSoundsCount")] {
      let count: Option<u16> = section.get(key).and_then(|count| count.trim().parse().ok());

      perception.write(field, count.unwrap_or(Self::DEFAULT_MEMORY));
    }

    perception.start_part("hearing");

    if section.contains_key(Self::MONSTER_KEY) {
      Self::read_monster(sections, name, section, &mut perception);
    } else {
      Self::read_stalker(sections, name, section, &mut perception);
    }

    perception.finish()
  }

  fn read_monster(
    sections: &mut CreatureSections<'_>,
    name: &str,
    section: &Section,
    perception: &mut DefinitionWriter,
  ) {
    Self::push_threshold(section, Self::MONSTER_KEY, perception);

    match section.get_f32("max_hear_dist") {
      Some(distance) => perception.write("max_distance", distance),
      None => sections.note(name, "max_hear_dist", "is missing, so it hears as far as sounds carry"),
    }

    perception.write("is_shot_whole", true);
  }

  /// Reads a stalker's factors from the section its `sound_perceive_section` names, its own by default.
  fn read_stalker(
    sections: &mut CreatureSections<'_>,
    name: &str,
    section: &Section,
    perception: &mut DefinitionWriter,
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

      perception.write(field, factor);
    }
  }

  fn push_threshold(section: &Section, key: &str, perception: &mut DefinitionWriter) {
    let threshold: f32 = section.get_f32(key).unwrap_or(Self::DEFAULT_THRESHOLD);

    perception.write("threshold", threshold);
  }
}
