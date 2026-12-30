use serde::Serialize;
use xrf_collections::BTreeMap;
use xrf_game_definition::DefinitionLoader;
use xrf_game_inventory::{SlotDefinition, SlotDefinitions};

use crate::input::input_action_definition::InputActionDefinition;

/// Input actions of a tree's definitions, by name.
#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize)]
#[serde(transparent)]
pub struct InputActionDefinitions {
  actions: BTreeMap<String, InputActionDefinition>,
}

impl InputActionDefinitions {
  /// Creates the table of `actions`, by name.
  pub fn new(actions: BTreeMap<String, InputActionDefinition>) -> Self {
    Self { actions }
  }

  /// Reads every input action of `loader`.
  ///
  /// It is a failure for one to have a name that the settings file cannot hold, and to name no slot, a slot twice, or
  /// one of `slots` whose item is never in hand.
  pub(crate) fn read(loader: &mut DefinitionLoader, slots: &SlotDefinitions) -> Self {
    let actions: BTreeMap<String, InputActionDefinition> = loader.read();

    for (name, action) in &actions {
      if !Self::is_name(name) {
        loader.push_definition_failure::<InputActionDefinition>(
          name,
          "takes a name of lowercase letters, digits and underscores that starts with a letter, as the settings hold it",
        );
      }

      if action.slots.is_empty() {
        loader.push_failure::<InputActionDefinition>(name, "slots", "is missing, so the action does nothing");
      }

      for (index, slot) in action.slots.iter().enumerate() {
        if action.slots[..index].contains(slot) {
          loader.push_failure::<InputActionDefinition>(name, "slots", format!("names '{}' twice", slot.get_name()));
        }

        let slot: &str = slot.get_name();
        let definition: Option<&SlotDefinition> = slots.find(slot).and_then(|id| slots.get(id));

        // The loader reports a slot that nothing declares.
        if definition.is_some_and(|slot| !slot.is_drawn) {
          loader.push_failure::<InputActionDefinition>(
            name,
            "slots",
            format!("names '{slot}', whose item is never in hand: the slot is not drawn"),
          );
        }
      }
    }

    Self::new(actions)
  }

  /// Returns whether a binding of the settings can hold `name`.
  fn is_name(name: &str) -> bool {
    name.starts_with(|first: char| first.is_ascii_lowercase())
      && name
        .chars()
        .all(|character| character.is_ascii_lowercase() || character.is_ascii_digit() || character == '_')
  }

  /// Returns each action with its name, in the order of the names.
  pub fn iter(&self) -> impl Iterator<Item = (&str, &InputActionDefinition)> {
    self.actions.iter().map(|(name, action)| (name.as_str(), action))
  }
}
