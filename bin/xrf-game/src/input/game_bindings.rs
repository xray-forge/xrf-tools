use xrf_collections::HashMap;
use xrf_game_contract::MovementInputKind;
use xrf_game_movement::{MovementCommand, MovementInput};
use xrf_game_platform::{PlatformEvent, PlatformEventKind};
use xrf_game_settings::{GameBindingSettings, GameInputSettings};

use crate::input::game_action::GameAction;
use crate::input::game_binding_press::GameBindingPress;
use crate::input::game_controls::GameControls;
use crate::input::game_input_key::GameInputKey;

/// Key bindings turning platform events into commands: the player's (`input.bindings`, `input.bindings_secondary`) over
/// the tree's (`GameControls`). Keys bind by scancode, so layouts never move them, and mouse buttons by button; mouse
/// motion turns presentation's control rotation (`GameControlRotation`), not a command.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GameBindings {
  keys: HashMap<GameInputKey, GameAction>,
  /// Whether lean keys toggle (`input.lookout_toggle`).
  is_lookout_toggled: bool,
}

impl Default for GameBindings {
  /// Creates Call of Pripyat's controls with nothing rebound.
  fn default() -> Self {
    Self::new(&GameControls::default(), &GameInputSettings::default())
  }
}

impl GameBindings {
  /// Creates bindings from the tree's `controls` with `input`'s keys over them; unknown key names are logged and the
  /// tree's binding stands.
  pub fn new(controls: &GameControls, input: &GameInputSettings) -> Self {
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
      is_lookout_toggled: input.lookout_toggle,
    }
  }

  /// Parses a key name: SDL's (`Left Shift`), X-Ray's (`kLSHIFT`) or an X-Ray mouse button (`mouse1`).
  pub fn find_key(name: &str) -> Option<GameInputKey> {
    GameInputKey::of_name(name)
  }

  /// Returns what `event` asks by the bindings: a held or released movement, a lean toggled on key down where lean keys
  /// toggle, the trigger or sights pressed or let go, or a one-shot action on key down (mode switch, reload, a slot,
  /// screenshot). Repeats are not presses; losing focus releases every movement, since its releases never arrive.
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
    GameBindingPress::Movement(MovementCommand::Input(MovementInput { at: event.at, kind }))
  }

  /// Returns the player's key for `action` in `bindings`; `None` when unbound or unknown, which is logged.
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
