use xrf_collections::{BTreeMap, BTreeSet};
use xrf_game_config::{ConfigIssue, ConfigIssues, Severity};
use xrf_game_definition::DefinitionReference;
use xrf_game_settings::GameInputSettings;
use xrf_game_state::InputActionDefinitions;

use crate::input::game_bound_action::GameBoundAction;
use crate::input::game_input_action::GameInputAction;

/// Every bindable action by name: the game's own, and those that its definitions declare.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub(crate) struct GameInputActions {
  /// Slots of each action that the definitions declare.
  slots: BTreeMap<String, Vec<String>>,
}

impl GameInputActions {
  /// Collects the actions of `definitions`. One with the name of an action of the game's own is left out.
  pub(crate) fn new(definitions: &InputActionDefinitions) -> Self {
    Self {
      slots: definitions
        .iter()
        .filter(|(name, _)| GameInputAction::of_name(name).is_none())
        .map(|(name, action)| {
          let slots: Vec<String> = action
            .slots
            .iter()
            .map(DefinitionReference::get_name)
            .map(String::from)
            .collect();

          (String::from(name), slots)
        })
        .collect(),
    }
  }

  /// Adds an issue for each of `definitions` that has the name of an action of the game's own.
  pub(crate) fn check(definitions: &InputActionDefinitions, issues: &mut ConfigIssues) {
    for (name, _) in definitions
      .iter()
      .filter(|(name, _)| GameInputAction::of_name(name).is_some())
    {
      issues.push(ConfigIssue {
        file: String::from("definitions"),
        section: Some(format!("input_action.{name}")),
        key: None,
        message: String::from("is left out: the game has an action of that name itself"),
        severity: Severity::Failure,
      });
    }
  }

  /// Lists the actions that the player's settings bind and nothing here has, such as those of a mod that is not played.
  pub(crate) fn list_unknown<'a>(&self, input: &'a GameInputSettings) -> BTreeSet<&'a str> {
    input
      .bindings
      .iter()
      .chain(input.bindings_secondary.iter())
      .map(|(name, _)| name)
      .filter(|name| self.find(name).is_none())
      .collect()
  }

  /// Returns the action `name`, or `None` when nothing has it.
  pub(crate) fn find(&self, name: &str) -> Option<GameBoundAction> {
    let name: &str = name.trim();

    GameInputAction::of_name(name)
      .map(GameBoundAction::BuiltIn)
      .or_else(|| self.slots.get(name).cloned().map(GameBoundAction::Slots))
  }

  /// Lists each action with its name, the game's own first.
  pub(crate) fn list(&self) -> Vec<(&str, GameBoundAction)> {
    GameInputAction::ALL
      .into_iter()
      .map(|action| (action.get_name(), GameBoundAction::BuiltIn(action)))
      .chain(
        self
          .slots
          .iter()
          .map(|(name, slots)| (name.as_str(), GameBoundAction::Slots(slots.clone()))),
      )
      .collect()
  }
}
