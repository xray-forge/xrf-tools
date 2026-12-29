use xrf_collections::BTreeMap;
use xrf_game_console::ConsoleAnswer;
use xrf_game_loop::LoopStepper;
use xrf_game_state::{
  DifficultyChoice, DifficultyDefinition, DifficultyDefinitions, DifficultyError, DifficultyPreset, GameState,
};

use crate::console::commands::rules::game_rules_difficulty_command::GameRulesDifficultyCommand;
use crate::read::game_read::GameRead;
use crate::read::rules::game_difficulty_report::GameDifficultyReport;

/// Read of `rules difficulty` with a difficulty: what the game plays of it, its values and its presets.
pub(crate) struct GameRulesDifficultyRead {
  pub(crate) difficulty: String,
}

impl GameRead for GameRulesDifficultyRead {
  type Report = Result<GameDifficultyReport, DifficultyError>;

  fn read(self, stepper: &LoopStepper<GameState>) -> Self::Report {
    let state: &GameState = stepper.get_state();
    let definitions: &DifficultyDefinitions = &state.static_data.difficulties;
    let definition: &DifficultyDefinition = definitions.get(&self.difficulty)?;
    let choice: DifficultyChoice = state
      .rules
      .difficulties
      .get(&self.difficulty)
      .cloned()
      .unwrap_or_else(|| DifficultyChoice::new(&definition.default));
    let values: BTreeMap<String, String> = definition
      .presets
      .get(&choice.preset)
      .into_iter()
      .flat_map(|DifficultyPreset { fields }| fields.iter())
      .map(|(path, value)| (String::from(path), value.to_string()))
      .chain(choice.values.clone())
      .collect();

    Ok(GameDifficultyReport {
      difficulty: self.difficulty,
      choice,
      values,
      presets: definition.presets.keys().cloned().collect(),
    })
  }

  /// Describes the preset, a line for each value, those set by hand marked, and the presets to pick from.
  fn describe(report: Self::Report) -> ConsoleAnswer {
    let GameDifficultyReport {
      difficulty,
      choice,
      values,
      presets,
    } = match report {
      Ok(report) => report,
      Err(error) => return ConsoleAnswer::fail(error.to_string()),
    };
    let mut lines: Vec<String> = vec![GameRulesDifficultyCommand::describe_choice(
      &difficulty,
      &DifficultyChoice::new(&choice.preset),
    )];

    lines.extend(values.iter().map(|(path, value)| {
      let mark: &str = if choice.values.contains_key(path) {
        " (by hand)"
      } else {
        ""
      };

      format!("  {path} = {value}{mark}")
    }));
    lines.push(format!("presets: {}", presets.join(", ")));

    ConsoleAnswer::succeed(lines)
  }
}
