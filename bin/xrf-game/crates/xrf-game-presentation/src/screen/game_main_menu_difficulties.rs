use xrf_collections::BTreeMap;
use xrf_game_command::{CommandArgumentError, CommandDeclaration};
use xrf_game_server::{GameDifficultyReport, GameRulesDifficultyArguments, GameRulesDifficultyCommand};
use xrf_game_state::{DifficultyChoice, GameDefinitions, GameRules, NewGameOptions};
use xrf_game_ui::UiMainMenuDifficulty;

use crate::screen::game_main_menu_awaited_preset::GameMainMenuAwaitedPreset;

/// Difficulties of the main menu, each with one preset shown as chosen.
///
/// Without a game a pick is for the next new game, and lasts the run. Over a game the rows are what it is played at,
/// and a pick is awaited until the menu closes on that game, which is told then. A game loaded or started in its place
/// never takes it. Either way a new game started from the menu is at the presets shown.
#[derive(Debug, Default)]
pub(crate) struct GameMainMenuDifficulties {
  /// Presets picked without a game, by difficulty, in place of those the tree's new game starts at.
  picked: BTreeMap<String, String>,
  /// Choices the running game plays; `None` without one, and until its loop published its rules.
  played: Option<BTreeMap<String, DifficultyChoice>>,
  /// Presets picked over the game that it has not taken yet, by difficulty.
  awaited: BTreeMap<String, GameMainMenuAwaitedPreset>,
  /// Whether the running game replays a recording, which refuses every change.
  is_replaying: bool,
}

impl GameMainMenuDifficulties {
  /// Line under a preset the game has not taken yet.
  const AWAITED: &str = "from the moment the game goes on";

  /// Follows the `rules` of the running game, `None` without one, and drops the picks it took.
  pub(crate) fn follow(&mut self, rules: Option<&GameRules>, is_replaying: bool) {
    self.played = rules.map(|rules| rules.difficulties.clone());
    self.is_replaying = is_replaying;

    let played: Option<&BTreeMap<String, DifficultyChoice>> = self.played.as_ref();

    self
      .awaited
      .retain(|name, awaited| played.and_then(|played| played.get(name)) == Some(&awaited.played));
  }

  /// Returns the console lines that tell the game the picks awaited, once, as the menu closes on it. While `is_held`
  /// by something else, the game takes none, so they stay awaited.
  pub(crate) fn send(&mut self, is_held: bool) -> Vec<Result<String, CommandArgumentError>> {
    self.awaited.retain(|_, awaited| is_held || !awaited.is_sent);

    self
      .awaited
      .iter_mut()
      .filter(|(_, awaited)| !awaited.is_sent)
      .map(|(difficulty, awaited)| {
        awaited.is_sent = true;

        Self::create_line(difficulty, &awaited.preset)
      })
      .collect()
  }

  /// Forgets the picks awaited, for a load that puts another game in place.
  pub(crate) fn forget_awaited(&mut self) {
    self.awaited.clear();
  }

  /// Returns the choice shown of each difficulty: the running game's, with the presets it has yet to take, or else a
  /// new game's by `definitions`, with the presets picked.
  pub(crate) fn list_choices(&self, definitions: &GameDefinitions) -> BTreeMap<String, DifficultyChoice> {
    let mut choices: BTreeMap<String, DifficultyChoice> = match &self.played {
      Some(played) => played.clone(),
      None => Self::list_started(definitions),
    };
    let presets: Vec<(&String, &String)> = match &self.played {
      Some(_) => self
        .awaited
        .iter()
        .map(|(name, awaited)| (name, &awaited.preset))
        .collect(),
      None => self.picked.iter().collect(),
    };

    for (difficulty, preset) in presets {
      choices.insert(difficulty.clone(), DifficultyChoice::new(preset));
    }

    choices
  }

  /// Creates a row for each of `choices` that `definitions` declare.
  pub(crate) fn create_rows(
    &self,
    definitions: &GameDefinitions,
    choices: &BTreeMap<String, DifficultyChoice>,
  ) -> Vec<UiMainMenuDifficulty> {
    choices
      .iter()
      .filter_map(|(name, choice)| {
        let report: GameDifficultyReport =
          GameDifficultyReport::new(name.as_str(), definitions.difficulties.get(name).ok()?, choice.clone());
        let mut values: Vec<String> = report.describe_values();

        if self.awaited.contains_key(name) {
          values.push(String::from(Self::AWAITED));
        }

        Some(UiMainMenuDifficulty {
          name: report.difficulty,
          presets: report.presets,
          preset: report.choice.preset,
          values,
        })
      })
      .collect()
  }

  /// Lists the words a `start` needs for a new game at the presets of `choices`, one for each that is not what a new
  /// game of `definitions` starts at.
  pub(crate) fn list_start_words(
    definitions: &GameDefinitions,
    choices: &BTreeMap<String, DifficultyChoice>,
  ) -> Vec<String> {
    let started: BTreeMap<String, DifficultyChoice> = Self::list_started(definitions);

    choices
      .iter()
      .filter(|(name, choice)| started.get(*name).is_none_or(|started| started.preset != choice.preset))
      .map(|(name, choice)| DifficultyChoice::create_word(name, &choice.preset))
      .collect()
  }

  /// Picks `preset` of `difficulty`, for the next new game or for the running one once the menu closes. Over a replay
  /// it returns the console line at once, whose refusal tells the reason.
  pub(crate) fn pick(&mut self, difficulty: String, preset: String) -> Option<Result<String, CommandArgumentError>> {
    let Some(played) = &self.played else {
      self.picked.insert(difficulty, preset);

      return None;
    };

    if self.is_replaying {
      return Some(Self::create_line(&difficulty, &preset));
    }

    let is_sent: bool = self.awaited.get(&difficulty).is_some_and(|awaited| awaited.is_sent);

    match played.get(&difficulty) {
      // A pick already sent needs this one after it, even back to the preset played.
      Some(played) if is_sent || *played != DifficultyChoice::new(&preset) => {
        self.awaited.insert(
          difficulty,
          GameMainMenuAwaitedPreset {
            preset,
            played: played.clone(),
            is_sent: false,
          },
        );
      }
      _ => {
        self.awaited.remove(&difficulty);
      }
    }

    None
  }

  /// Creates the console line that plays the running game at `preset` of `difficulty`.
  pub(crate) fn create_line(difficulty: &str, preset: &str) -> Result<String, CommandArgumentError> {
    GameRulesDifficultyCommand::create_release_line(&GameRulesDifficultyArguments {
      difficulty: Some(String::from(difficulty)),
      preset: Some(String::from(preset)),
      value: None,
    })
  }

  /// Returns the choices a new game started from the menu plays by `definitions` alone.
  fn list_started(definitions: &GameDefinitions) -> BTreeMap<String, DifficultyChoice> {
    match definitions.resolve_new_game(NewGameOptions::default()) {
      Ok(game) => game.rules.difficulties,
      // Its start tells the reason.
      Err(_) => BTreeMap::new(),
    }
  }
}
