use xrf_collections::HashMap;
use xrf_game_contract::MovementInputKind;
use xrf_game_movement::MovementInput;
use xrf_game_platform::{PlatformEvent, PlatformEventKind};
use xrf_game_settings::{GameBindingSettings, GameInputSettings};

use crate::input::game_action::GameAction;
use crate::input::game_binding_press::GameBindingPress;
use crate::input::game_controls::GameControls;
use crate::input::game_input_key::GameInputKey;
use crate::input::game_slot_actions::GameSlotActions;

/// Key bindings that turn platform events into commands.
///
/// The player's keys (`input.bindings`, `input.bindings_secondary`) override the tree's (`GameControls`). Keys bind by
/// scancode, so a keyboard layout never moves them. Mouse motion is not a command: it turns the control rotation
/// (`GameControlRotation`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct GameBindings {
  keys: HashMap<GameInputKey, GameAction>,
  slots: GameSlotActions,
  /// Whether the lean keys toggle (`input.lookout_toggle`).
  is_lookout_toggled: bool,
}

impl Default for GameBindings {
  /// Creates Call of Pripyat's bindings, in a game without slots.
  fn default() -> Self {
    Self::new(
      &GameControls::default(),
      &GameSlotActions::default(),
      &GameInputSettings::default(),
    )
  }
}

impl GameBindings {
  /// Creates bindings from the tree's `controls`, overridden by `input`'s keys, whose slot actions draw `slots`.
  /// Unknown key names are logged and ignored.
  pub(crate) fn new(controls: &GameControls, slots: &GameSlotActions, input: &GameInputSettings) -> Self {
    let mut keys: HashMap<GameInputKey, GameAction> = HashMap::new();

    for action in GameAction::ALL {
      let primary: Option<GameInputKey> =
        Self::find_bound(action, &input.bindings).or_else(|| controls.get_primary(action));
      let secondary: Option<GameInputKey> =
        Self::find_bound(action, &input.bindings_secondary).or_else(|| controls.get_secondary(action));

      for key in primary.into_iter().chain(secondary) {
        keys.insert(key, action);
      }
    }

    Self {
      keys,
      slots: slots.clone(),
      is_lookout_toggled: input.lookout_toggle,
    }
  }

  /// Parses an SDL key name (`Left Shift`), an X-Ray one (`kLSHIFT`) or an X-Ray mouse button (`mouse1`).
  pub(crate) fn find_key(name: &str) -> Option<GameInputKey> {
    GameInputKey::of_name(name)
  }

  /// Returns the request of `event` under the bindings, ignoring key repeats.
  ///
  /// Lean keys toggle on key down when so configured. Losing focus releases every movement, since the key releases
  /// never arrive.
  pub(crate) fn read(&self, event: &PlatformEvent) -> Option<GameBindingPress> {
    let (key, is_down): (GameInputKey, bool) = match &event.kind {
      PlatformEventKind::Key {
        scancode,
        is_down,
        is_repeat: false,
      } => (GameInputKey::Key(*scancode), *is_down),
      PlatformEventKind::MouseButton { button, is_down, .. } => (GameInputKey::Mouse(*button), *is_down),
      PlatformEventKind::Focused { is_focused: false } => {
        return Some(Self::create_movement(event, MovementInputKind::ReleaseAll));
      }
      _ => return None,
    };
    let action: GameAction = *self.keys.get(&key)?;

    if self.is_lookout_toggled
      && let Some(lean) = action.get_lean()
    {
      return is_down.then(|| Self::create_movement(event, MovementInputKind::ToggleLean(lean)));
    }

    if let Some(slot) = self.slots.find(action) {
      return is_down.then(|| GameBindingPress::Slot(String::from(slot)));
    }

    match action.get_movement() {
      Some(movement) => Some(Self::create_movement(
        event,
        MovementInputKind::Action {
          action: movement,
          is_pressed: is_down,
        },
      )),
      None => action.get_press(is_down),
    }
  }

  fn create_movement(event: &PlatformEvent, kind: MovementInputKind) -> GameBindingPress {
    GameBindingPress::Movement(MovementInput { at: event.at, kind })
  }

  /// Returns the player's key for `action` in `bindings`, or `None` when it is unbound or unknown, which is logged.
  fn find_bound(action: GameAction, bindings: &GameBindingSettings) -> Option<GameInputKey> {
    let name: &str = action.get_setting(bindings)?;
    let key: Option<GameInputKey> = Self::find_key(name);

    if key.is_none() {
      log::warn!(
        "Binding {} to '{name}' left out: no key is named so; the tree's binding stands",
        action.get_name()
      );
    }

    key
  }
}
