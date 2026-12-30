use xrf_collections::BTreeMap;
use xrf_game_inventory::SlotDefinitions;

use crate::input::game_action::GameAction;

/// Slot that each slot action draws, by the `input_action` of the game's slots.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct GameSlotActions {
  slots: BTreeMap<GameAction, String>,
}

impl GameSlotActions {
  /// Reads the action of each of `slots` that has one. A name that is no slot action, and an action that an earlier
  /// slot has, are logged and ignored.
  pub(crate) fn of_slots(slots: &SlotDefinitions) -> Self {
    let mut actions: Self = Self::default();

    for (id, slot) in slots.iter() {
      let (Some(name), Some(input_action)) = (slots.get_name(id), slot.input_action.as_deref()) else {
        continue;
      };

      match GameAction::of_name(input_action).filter(|action| action.is_slot()) {
        None => log::warn!("Slot '{name}' has no key: no action that draws a slot is named '{input_action}'"),
        Some(action) => {
          if let Some(earlier) = actions.slots.get(&action) {
            log::warn!("Slot '{name}' has no key: '{input_action}' draws '{earlier}'");
          } else {
            actions.slots.insert(action, String::from(name));
          }
        }
      }
    }

    actions
  }

  /// Returns the slot that `action` draws, or `None` for an action that draws none.
  pub(crate) fn find(&self, action: GameAction) -> Option<&str> {
    self.slots.get(&action).map(String::as_str)
  }
}
