use xrf_collections::BTreeSet;
use xrf_game_death::LootCountsDefinitions;
use xrf_game_definition::DefinitionWriter;
use xrf_game_state::DifficultyDefinition;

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

  /// Its presets, from the easiest.
  const PRESETS: [&'static str; 4] = ["novice", Self::DEFAULT_PRESET, "veteran", "master"];

  /// Writes the difficulty, whose presets differ in loot alone: each takes the counts of its name when they are one of
  /// `loot_counts`, and the default ones otherwise. Without default counts it writes none.
  ///
  /// No preset sets what the player deals, which leaves it to a difficulty that a game adds. X-Ray has only a hit power
  /// for each level on a weapon, which the weapons' import writes as one.
  pub(crate) fn read_all(loot_counts: &BTreeSet<&str>) -> DefinitionText {
    let mut text: DefinitionText = DefinitionText::new(Self::PATH);
    let mut definition: DefinitionWriter = DefinitionWriter::new::<DifficultyDefinition>();

    if !loot_counts.contains(LootCountsDefinitions::DEFAULT) {
      return text;
    }

    definition.write("default", Self::DEFAULT_PRESET);

    for preset in Self::PRESETS {
      let counts: &str = if loot_counts.contains(preset) {
        preset
      } else {
        LootCountsDefinitions::DEFAULT
      };

      definition.write(&format!("presets.{preset}.death_loot"), counts);
    }

    text.push(Self::NAME, &definition.finish());

    text
  }
}
