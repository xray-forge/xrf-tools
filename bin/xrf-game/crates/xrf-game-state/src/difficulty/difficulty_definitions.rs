use serde::Serialize;
use xrf_collections::BTreeMap;
use xrf_definition::DefinitionNames;
use xrf_game_definition::{DefinitionFieldIssue, DefinitionFields, DefinitionLoader};
use xrf_text::EditDistance;

use crate::difficulty::difficulty_choice::DifficultyChoice;
use crate::difficulty::difficulty_command::DifficultyCommand;
use crate::difficulty::difficulty_definition::DifficultyDefinition;
use crate::difficulty::difficulty_error::DifficultyError;
use crate::difficulty::difficulty_preset::DifficultyPreset;
use crate::difficulty::difficulty_values::DifficultyValues;

/// Difficulties of a tree's definitions, by name.
#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize)]
#[serde(transparent)]
pub struct DifficultyDefinitions {
  difficulties: BTreeMap<String, DifficultyDefinition>,
}

impl DifficultyDefinitions {
  /// Reads every difficulty of `loader`.
  ///
  /// It is a failure for a default to be none of the presets, and for two difficulties to set one value.
  pub(crate) fn read(loader: &mut DefinitionLoader) -> Self {
    let difficulties: BTreeMap<String, DifficultyDefinition> = loader.read();
    let mut owners: BTreeMap<&str, &str> = BTreeMap::new();

    for (name, difficulty) in &difficulties {
      if let Err(message) = Self::check_preset(difficulty, &difficulty.default) {
        loader.push_failure::<DifficultyDefinition>(name, "default", message);
      }

      for (preset, DifficultyPreset { fields }) in &difficulty.presets {
        for (path, _) in fields.iter() {
          let owner: &str = owners.entry(path).or_insert(name);

          if owner != name {
            loader.push_failure::<DifficultyDefinition>(
              name,
              &format!("presets.{preset}.{path}"),
              format!("is a value of [difficulty.{owner}], and only one difficulty may set it"),
            );
          }
        }
      }
    }

    Self { difficulties }
  }

  /// Returns every difficulty by its name.
  pub fn iter(&self) -> impl Iterator<Item = (&str, &DifficultyDefinition)> {
    self
      .difficulties
      .iter()
      .map(|(name, difficulty)| (name.as_str(), difficulty))
  }

  /// Returns the difficulty `name`.
  ///
  /// # Errors
  ///
  /// Returns an error for a name that no definition declares.
  pub fn get(&self, name: &str) -> Result<&DifficultyDefinition, DifficultyError> {
    self.difficulties.get(name).ok_or_else(|| DifficultyError::Undeclared {
      difficulty: String::from(name),
      closest: EditDistance::find_closest(name, self.difficulties.keys().map(String::as_str)).map(String::from),
    })
  }

  /// Adds to `choices` every difficulty that they leave out, at its default preset, and returns the names added.
  pub fn complete(&self, choices: &mut BTreeMap<String, DifficultyChoice>) -> Vec<&str> {
    let mut added: Vec<&str> = Vec::new();

    for (name, difficulty) in &self.difficulties {
      if !choices.contains_key(name) {
        choices.insert(name.clone(), DifficultyChoice::new(&difficulty.default));
        added.push(name);
      }
    }

    added
  }

  /// Returns `choices` as `command` changes them. Whether they can be played is known once [joined](Self::join).
  ///
  /// # Errors
  ///
  /// Returns an error for a value set by hand of a difficulty that no definition declares, or that belongs to another.
  pub fn change(
    &self,
    choices: &BTreeMap<String, DifficultyChoice>,
    command: DifficultyCommand,
  ) -> Result<BTreeMap<String, DifficultyChoice>, DifficultyError> {
    let mut changed: BTreeMap<String, DifficultyChoice> = choices.clone();

    match command {
      DifficultyCommand::SetPreset { difficulty, preset } => {
        changed.insert(difficulty, DifficultyChoice::new(preset));
      }
      DifficultyCommand::SetValue {
        difficulty,
        path,
        value,
      } => {
        let default: &str = &self.get(&difficulty)?.default;

        self.check_owner(&difficulty, &path, choices)?;

        changed
          .entry(difficulty)
          .or_insert_with(|| DifficultyChoice::new(default))
          .values
          .insert(path, value);
      }
    }

    Ok(changed)
  }

  /// Joins the values that `choices` give: those of each preset chosen, and over them those set by hand. A definition
  /// they name must be one of `names`.
  ///
  /// # Errors
  ///
  /// Returns an error for a difficulty or a preset that no definition declares, for a value set by hand that belongs to
  /// another difficulty, and for values that do not read.
  pub fn join(
    &self,
    choices: &BTreeMap<String, DifficultyChoice>,
    names: &DefinitionNames,
  ) -> Result<DifficultyValues, DifficultyError> {
    let mut joined: DefinitionFields = DefinitionFields::default();

    for (name, choice) in choices {
      joined.merge(&self.get_preset(name, &choice.preset)?.fields);

      for (path, value) in &choice.values {
        self.check_owner(name, path, choices)?;
        joined.set(path, value);
      }
    }

    joined
      .read(names)
      .map_err(|issues: Vec<DefinitionFieldIssue>| DifficultyError::Values {
        problems: issues
          .into_iter()
          .map(|DefinitionFieldIssue { path, message }| format!("difficulty value '{path}': {message}"))
          .collect(),
      })
  }

  /// Checks that `difficulty` has the preset `name`.
  ///
  /// # Errors
  ///
  /// Returns the reason it has not, phrased with the field that names the preset as its subject.
  pub(crate) fn check_preset(difficulty: &DifficultyDefinition, name: &str) -> Result<(), String> {
    if difficulty.presets.contains_key(name) {
      return Ok(());
    }

    let closest: String = Self::find_closest_preset(difficulty, name)
      .map(|closest| format!("; did you mean '{closest}'?"))
      .unwrap_or_default();

    Err(format!("is '{name}', which is no preset of the difficulty{closest}"))
  }

  /// Returns the preset `preset` of the difficulty `name`.
  fn get_preset(&self, name: &str, preset: &str) -> Result<&DifficultyPreset, DifficultyError> {
    let difficulty: &DifficultyDefinition = self.get(name)?;

    difficulty
      .presets
      .get(preset)
      .ok_or_else(|| DifficultyError::MissingPreset {
        difficulty: String::from(name),
        preset: String::from(preset),
        closest: Self::find_closest_preset(difficulty, preset).map(String::from),
      })
  }

  fn find_closest_preset<'a>(difficulty: &'a DifficultyDefinition, name: &str) -> Option<&'a str> {
    EditDistance::find_closest(name, difficulty.presets.keys().map(String::as_str))
  }

  /// Checks that the value at `path` belongs to no difficulty but `name`: to none with a preset that sets it, and to
  /// none whose choice in `choices` has it set by hand.
  fn check_owner(
    &self,
    name: &str,
    path: &str,
    choices: &BTreeMap<String, DifficultyChoice>,
  ) -> Result<(), DifficultyError> {
    let owners = self
      .difficulties
      .iter()
      .filter(|(_, difficulty)| difficulty.presets.values().any(|preset| preset.fields.contains(path)))
      .map(|(owner, _)| owner);
    let holders = choices
      .iter()
      .filter(|(_, choice)| choice.values.contains_key(path))
      .map(|(holder, _)| holder);

    match owners.chain(holders).find(|owner| *owner != name) {
      Some(owner) => Err(DifficultyError::Owned {
        difficulty: String::from(name),
        path: String::from(path),
        owner: owner.clone(),
      }),
      None => Ok(()),
    }
  }
}
