use std::fmt::{self, Display, Formatter};

use serde::{Deserialize, Serialize};
use xrf_collections::BTreeMap;
use xrf_game_serialization::StateSerialize;

/// Choice that a game plays of one difficulty: a preset, by name, and the values set by hand over it. A preset that
/// changes between two loads of a game changes the game too.
#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq, Serialize, StateSerialize)]
#[serde(deny_unknown_fields)]
pub struct DifficultyChoice {
  pub preset: String,
  /// Values set by hand, by their paths, as a definition writes them.
  #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
  pub values: BTreeMap<String, String>,
}

impl DifficultyChoice {
  /// Sign between a difficulty and its preset where one word names both, as `gameplay:veteran`.
  pub const PRESET_SEPARATOR: char = ':';

  /// Chooses `preset` with none of its values set by hand.
  pub fn new(preset: impl Into<String>) -> Self {
    Self {
      preset: preset.into(),
      values: BTreeMap::new(),
    }
  }

  /// Writes `difficulty` and its `preset` in one word, as [`Self::parse`] reads them.
  pub fn create_word(difficulty: &str, preset: &str) -> String {
    format!("{difficulty}{}{preset}", Self::PRESET_SEPARATOR)
  }

  /// Reads the word `text`, as `gameplay:veteran`, into the difficulty it names and the choice of its preset.
  ///
  /// # Errors
  ///
  /// Returns the reason for a word that does not name both.
  pub fn parse(text: &str) -> Result<(String, Self), String> {
    match text.split_once(Self::PRESET_SEPARATOR) {
      Some((difficulty, preset)) if !difficulty.is_empty() && !preset.is_empty() => {
        Ok((String::from(difficulty), Self::new(preset)))
      }
      _ => Err(format!(
        "'{text}' does not name a difficulty and its preset: write <difficulty>{}<preset>",
        Self::PRESET_SEPARATOR
      )),
    }
  }
}

impl Display for DifficultyChoice {
  /// Writes `hard`, or `hard (damage_dealt = 0.9 by hand)`.
  fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
    formatter.write_str(&self.preset)?;

    if self.values.is_empty() {
      return Ok(());
    }

    let values: Vec<String> = self
      .values
      .iter()
      .map(|(path, value)| format!("{path} = {value}"))
      .collect();

    write!(formatter, " ({} by hand)", values.join(", "))
  }
}
