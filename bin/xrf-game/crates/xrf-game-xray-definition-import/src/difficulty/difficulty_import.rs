use xrf_collections::BTreeSet;
use xrf_game_death::LootCountsDefinitions;
use xrf_game_definition::DefinitionWriter;
use xrf_game_state::DifficultyDefinition;

use crate::creature::creature_health_import::CreatureHealthImport;
use crate::creature::creature_sections::CreatureSections;
use crate::creature::hit_immunities_import::HitImmunitiesImport;
use crate::import::config_section::ConfigSection;
use crate::import::definition_text::DefinitionText;

/// Import of X-Ray's one difficulty (`ESingleGameDifficulty`), whose levels are fixed in its code, as the presets of
/// the difficulty `gameplay`.
pub(crate) struct DifficultyImport;

impl DifficultyImport {
  /// File for difficulties, under a tree's `definitions`.
  const PATH: &'static str = "game/difficulties.ltx";

  /// Name of the difficulty.
  const NAME: &'static str = "gameplay";

  /// Preset of a game that chooses none (`g_SingleGameDifficulty`).
  const DEFAULT_PRESET: &'static str = "stalker";

  /// Names of the presets, from the easiest.
  const PRESETS: [&'static str; 4] = ["novice", Self::DEFAULT_PRESET, "veteran", "master"];

  /// Start of the name of each level's section of the player's immunities, before the name of its preset.
  const IMMUNITIES: &'static str = "actor_immunities_gd_";

  /// Start of the name of each level's section of the player's last chance (`LoadTwoHitsDeathParams`).
  const LAST_CHANCE: &'static str = "actor_thd_gd_";

  /// Returns whether every level has a section of the player's immunities, which X-Ray requires.
  pub(crate) fn has_immunities(sections: &CreatureSections<'_>) -> bool {
    Self::list_missing(sections, Self::IMMUNITIES).is_empty()
  }

  /// Writes the difficulty, with what differs between X-Ray's levels: how the player takes hits, and what the dead
  /// drop. Without any of these it writes none.
  ///
  /// Each preset takes the counts of its name when they are one of `loot_counts`, and the default ones otherwise. The
  /// numbers of the last chance are written even where they are 0, since a level's stand in for the actor's own.
  ///
  /// No preset scales what the player deals or takes as a whole, which leaves that to a difficulty that a game adds.
  /// X-Ray has only a hit power for each level on a weapon, which the weapons' import writes as one.
  pub(crate) fn read_all(sections: &mut CreatureSections<'_>, loot_counts: &BTreeSet<&str>) -> DefinitionText {
    let mut text: DefinitionText = DefinitionText::new(Self::PATH);
    let mut definition: DefinitionWriter = DefinitionWriter::new::<DifficultyDefinition>();
    let has_loot: bool = loot_counts.contains(LootCountsDefinitions::DEFAULT);
    let has_immunities: bool = Self::has_immunities(sections);
    // X-Ray sets the last chance of each level with its immunities, to nothing where the section is missing.
    let has_last_chance: bool =
      has_immunities || Self::list_missing(sections, Self::LAST_CHANCE).len() < Self::PRESETS.len();

    Self::note_missing_immunities(sections);

    if !has_loot && !has_immunities && !has_last_chance {
      return text;
    }

    definition.write("default", Self::DEFAULT_PRESET);

    for preset in Self::PRESETS {
      definition.start_part(&format!("presets.{preset}"));

      if has_loot {
        let counts: &str = if loot_counts.contains(preset) {
          preset
        } else {
          LootCountsDefinitions::DEFAULT
        };

        definition.write("death_loot", counts);
      }

      if has_last_chance {
        let section: Option<ConfigSection<'_>> = sections.get(&format!("{}{preset}", Self::LAST_CHANCE));

        for (field, value) in CreatureHealthImport::read_last_chance(section) {
          definition.write(field, value);
        }
      }

      if has_immunities {
        Self::read_immunities(sections, &format!("{}{preset}", Self::IMMUNITIES), &mut definition);
      }
    }

    text.push(Self::NAME, &definition.finish());

    text
  }

  /// Returns the names of the sections, starting with `start`, that levels have none of.
  fn list_missing(sections: &CreatureSections<'_>, start: &str) -> Vec<String> {
    Self::PRESETS
      .iter()
      .map(|preset| format!("{start}{preset}"))
      .filter(|name| sections.get(name).is_none())
      .collect()
  }

  /// Notes each missing section of the player's immunities when other levels have one, which the import then leaves
  /// out.
  fn note_missing_immunities(sections: &mut CreatureSections<'_>) {
    let missing: Vec<String> = Self::list_missing(sections, Self::IMMUNITIES);

    if missing.len() < Self::PRESETS.len() {
      for name in missing {
        sections.note_section(&name, "is missing, so no difficulty gives the player's immunities");
      }
    }
  }

  /// Reads the player's immunities from the section `name`.
  fn read_immunities(sections: &mut CreatureSections<'_>, name: &str, definition: &mut DefinitionWriter) {
    let Some(section) = sections.get(name) else {
      return;
    };

    for (damage_type, factor) in HitImmunitiesImport::read_factors(sections, name, section) {
      definition.write(&format!("immunities.{damage_type}"), factor);
    }
  }
}
