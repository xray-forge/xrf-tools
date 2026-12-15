use xrf_game_platform::{PlatformEventKind, PlatformScancode};

use crate::play::game_play::GamePlay;

/// Creates a key down or up event, repeated or not.
fn key(name: &str, is_down: bool, is_repeat: bool) -> PlatformEventKind {
  PlatformEventKind::Key {
    scancode: PlatformScancode::from_name(name).expect("a key SDL names"),
    is_down,
    is_repeat,
  }
}

#[test]
fn takes_escape_no_layer_kept_as_the_menu_once_however_long_it_is_held() {
  assert!(GamePlay::is_escape_menu(&key("Escape", true, false)));
  assert!(
    !GamePlay::is_escape_menu(&key("Escape", true, true)),
    "a repeat opens nothing"
  );
  assert!(!GamePlay::is_escape_menu(&key("Escape", false, false)));
  // The Pause key is the player's pause, which the overlay takes beside the quick keys, and opens no menu.
  assert!(!GamePlay::is_escape_menu(&key("Pause", true, false)));
}
