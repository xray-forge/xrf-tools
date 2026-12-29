use xrf_collections::BTreeMap;
use xrf_game_state::{DifficultyChoice, DifficultyDefinition, DifficultyPreset};

/// Preset and values that a game plays of one difficulty, with the presets to pick from.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct GameDifficultyReport {
  /// Name of its definition.
  pub difficulty: String,
  pub choice: DifficultyChoice,
  /// Values written in the preset, with those set by hand in their place or beside them, by their paths.
  pub values: BTreeMap<String, String>,
  /// Names of its presets, in the order of the definition.
  pub presets: Vec<String>,
}

impl GameDifficultyReport {
  /// Creates the report of `choice` in the difficulty `name`, whose definition is `definition`.
  pub fn new(name: impl Into<String>, definition: &DifficultyDefinition, choice: DifficultyChoice) -> Self {
    let values: BTreeMap<String, String> = definition
      .presets
      .get(&choice.preset)
      .into_iter()
      .flat_map(|DifficultyPreset { fields }| fields.iter())
      .map(|(path, value)| (String::from(path), value.to_string()))
      .chain(choice.values.clone())
      .collect();

    Self {
      difficulty: name.into(),
      choice,
      values,
      presets: definition.presets.keys().cloned().collect(),
    }
  }

  /// Describes each value in a line, as `damage_dealt = 0.8`, those set by hand marked.
  pub fn describe_values(&self) -> Vec<String> {
    self
      .values
      .iter()
      .map(|(path, value)| {
        let mark: &str = if self.choice.values.contains_key(path) {
          " (by hand)"
        } else {
          ""
        };

        format!("{path} = {value}{mark}")
      })
      .collect()
  }
}
