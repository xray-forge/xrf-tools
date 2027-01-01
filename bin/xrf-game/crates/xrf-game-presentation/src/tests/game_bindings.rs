use std::path::PathBuf;
use std::time::Duration;

use xrf_game_config::ConfigIssues;
use xrf_game_contract::{MovementAction, MovementInputKind, MovementLean, WeaponCommand};
use xrf_game_movement::MovementInput;
use xrf_game_platform::{PlatformEvent, PlatformEventKind, PlatformMouseButton, PlatformPointer, PlatformScancode};
use xrf_game_server::{GameConfigs, GameFileSystem};
use xrf_game_settings::GameInputSettings;
use xrf_testing::GeneratedTree;

use crate::input::game_binding_press::GameBindingPress;
use crate::input::game_bindings::GameBindings;
use crate::input::game_controls::GameControls;
use crate::input::game_input_actions::GameInputActions;
use crate::input::game_input_key::GameInputKey;
use crate::input::game_key_names::GameKeyNames;
use crate::tests::fixtures::{create_actions, create_input_actions};

const AT: Duration = Duration::from_millis(42);

fn event(kind: PlatformEventKind) -> PlatformEvent {
  PlatformEvent { at: AT, kind }
}

fn key(scancode: u16, is_down: bool, is_repeat: bool) -> PlatformEvent {
  event(PlatformEventKind::Key {
    scancode: PlatformScancode(scancode),
    is_down,
    is_repeat,
  })
}

fn button(button: PlatformMouseButton, is_down: bool) -> PlatformEvent {
  event(PlatformEventKind::MouseButton {
    button,
    is_down,
    x: 0.0,
    y: 0.0,
  })
}

fn movement(kind: MovementInputKind) -> Option<GameBindingPress> {
  Some(GameBindingPress::Movement(MovementInput { at: AT, kind }))
}

const TOGGLE: Option<GameBindingPress> = Some(GameBindingPress::Noclip);

#[test]
fn reads_a_bound_key_by_its_place_and_skips_its_repeats() {
  let bindings: GameBindings = GameBindings::default();

  assert_eq!(
    bindings.read(&key(26, true, false)),
    movement(MovementInputKind::Action {
      action: MovementAction::Forward,
      is_pressed: true,
    })
  );
  assert_eq!(
    bindings.read(&key(225, false, false)),
    movement(MovementInputKind::Action {
      action: MovementAction::Accel,
      is_pressed: false,
    })
  );
  assert_eq!(bindings.read(&key(26, true, true)), None);
  // F11 is unbound.
  assert_eq!(bindings.read(&key(68, true, false)), None);
}

#[test]
fn reads_the_noclip_key_as_a_mode_toggle_on_its_press_alone() {
  let bindings: GameBindings = GameBindings::default();

  assert_eq!(bindings.read(&key(17, true, false)), TOGGLE);
  assert_eq!(bindings.read(&key(17, true, true)), None);
  assert_eq!(bindings.read(&key(17, false, false)), None);
}

#[test]
fn leans_on_q_and_e_while_held_or_toggles_on_their_presses_alone() {
  let held: GameBindings = GameBindings::default();
  let toggled: GameBindings = GameBindings::new(
    &GameControls::default(),
    &GameInputActions::default(),
    &GameInputSettings {
      lookout_toggle: true,
      ..GameInputSettings::default()
    },
  );

  assert_eq!(
    held.read(&key(20, true, false)),
    movement(MovementInputKind::Action {
      action: MovementAction::LeanLeft,
      is_pressed: true,
    })
  );
  assert_eq!(
    held.read(&key(8, false, false)),
    movement(MovementInputKind::Action {
      action: MovementAction::LeanRight,
      is_pressed: false,
    })
  );
  assert_eq!(
    toggled.read(&key(8, true, false)),
    movement(MovementInputKind::ToggleLean(MovementLean::Right))
  );
  assert_eq!(toggled.read(&key(8, true, true)), None, "a repeat toggles nothing");
  assert_eq!(toggled.read(&key(8, false, false)), None, "let go, nothing");
}

#[test]
fn screenshot_reads_the_trees_f12_and_rebinds() {
  let screenshot: Option<GameBindingPress> = Some(GameBindingPress::Screenshot);
  let mut issues: ConfigIssues = ConfigIssues::default();
  let controls: GameControls = GameControls::read("bind screenshot kF12\n", &GameInputActions::default(), &mut issues);
  let tree: GameBindings = GameBindings::new(&controls, &GameInputActions::default(), &GameInputSettings::default());

  assert!(issues.iter().next().is_none());
  assert_eq!(tree.read(&key(69, true, false)), screenshot, "pressed, once");
  assert_eq!(tree.read(&key(69, true, true)), None, "a repeat is no shot");
  assert_eq!(tree.read(&key(69, false, false)), None, "let go, nothing");
  assert_eq!(
    GameBindings::default().read(&key(69, true, false)),
    screenshot,
    "Call of Pripyat's own binds it too"
  );

  let mut input: GameInputSettings = GameInputSettings::default();

  input.bindings.set("screenshot", Some(String::from("F11")));

  let rebound: GameBindings = GameBindings::new(&controls, &GameInputActions::default(), &input);

  assert_eq!(rebound.read(&key(68, true, false)), screenshot);
  assert_eq!(rebound.read(&key(69, true, false)), None, "F12 let go once rebound");
}

#[test]
fn reads_the_trees_controls_and_lays_the_players_bindings_over_them() {
  let mut issues: ConfigIssues = ConfigIssues::default();
  let controls: GameControls = GameControls::read(
    "unbindall\nbind forward kUP ; the arrows\nbind_sec forward kW\nbind back kDOWN\nbind wpn_fire mouse1\n\
     bind jump mouse2\nbind wpn_2 k2\nbind fly kNOWHERE\n",
    &GameInputActions::default(),
    &mut issues,
  );
  let mut input: GameInputSettings = GameInputSettings::default();

  input.bindings.set("back", Some(String::from("S")));
  input.bindings_secondary.set("jump", Some(String::from("kSPACE")));
  input.bindings.set("crouch", Some(String::from("Nowhere")));
  input.bindings.set("fly", Some(String::from("X")));

  let bindings: GameBindings = GameBindings::new(&controls, &GameInputActions::default(), &input);
  let pressed = |action: MovementAction| {
    movement(MovementInputKind::Action {
      action,
      is_pressed: true,
    })
  };

  // The tree's main and second keys, with back rebound by the player and jump's second key by its X-Ray name.
  assert_eq!(bindings.read(&key(82, true, false)), pressed(MovementAction::Forward));
  assert_eq!(bindings.read(&key(26, true, false)), pressed(MovementAction::Forward));
  assert_eq!(bindings.read(&key(22, true, false)), pressed(MovementAction::Back));
  assert_eq!(bindings.read(&key(81, true, false)), None);
  assert_eq!(bindings.read(&key(44, true, false)), pressed(MovementAction::Up));
  // Actions the tree leaves unbound stay so, an unknown name keeps the tree's key, and noclip defaults to N.
  assert_eq!(bindings.read(&key(224, true, false)), None);
  assert_eq!(bindings.read(&key(17, true, false)), TOGGLE);
  assert_eq!(
    bindings.read(&button(PlatformMouseButton::Right, true)),
    pressed(MovementAction::Up)
  );
  assert_eq!(
    bindings.read(&button(PlatformMouseButton::Left, true)),
    Some(GameBindingPress::Weapon(WeaponCommand::Fire { is_down: true }))
  );
  assert!(issues.iter().next().is_none(), "{issues:?}");
}

#[test]
fn reads_the_trigger_and_sights_both_ways_and_other_weapon_keys_on_their_press() {
  let bindings: GameBindings = GameBindings::default();
  let weapon = |command: WeaponCommand| Some(GameBindingPress::Weapon(command));

  assert_eq!(
    bindings.read(&button(PlatformMouseButton::Left, false)),
    weapon(WeaponCommand::Fire { is_down: false })
  );
  assert_eq!(
    bindings.read(&button(PlatformMouseButton::Right, true)),
    weapon(WeaponCommand::Aim { is_down: true })
  );
  assert_eq!(bindings.read(&key(21, true, false)), weapon(WeaponCommand::Reload));
  assert_eq!(bindings.read(&key(21, false, false)), None, "let go, nothing");
  assert_eq!(
    bindings.read(&key(28, true, false)),
    weapon(WeaponCommand::NextAmmoType)
  );
  assert_eq!(
    bindings.read(&key(25, true, false)),
    weapon(WeaponCommand::SwitchAttack)
  );
  assert_eq!(
    bindings.read(&key(39, true, false)),
    weapon(WeaponCommand::FireMode { is_next: true })
  );
  assert_eq!(
    bindings.read(&key(38, true, false)),
    weapon(WeaponCommand::FireMode { is_next: false })
  );
  assert_eq!(
    bindings.read(&key(32, true, false)),
    None,
    "this game declares no such action"
  );
}

#[test]
fn draws_the_slots_of_the_actions_the_definitions_declare_by_the_keys_of_the_tree_and_the_players() {
  let actions: GameInputActions = create_actions(&[
    ("wpn_3", &["back"]),
    ("draw_tool", &["wrist", "belt"]),
    ("draw_nothing", &["legs"]),
    ("forward", &["legs"]),
  ]);
  let mut issues: ConfigIssues = ConfigIssues::default();
  let mut input: GameInputSettings = GameInputSettings::default();

  input.bindings.set("draw_nothing", Some(String::from("K")));

  let controls: GameControls = GameControls::read(
    "bind wpn_3 k3\nbind draw_tool kT\nbind forward kW\nbind wpn_1 k1\n",
    &actions,
    &mut issues,
  );
  let bindings: GameBindings = GameBindings::new(&controls, &actions, &input);
  let slots = |names: &[&str]| {
    let names: Vec<String> = names.iter().copied().map(String::from).collect();

    Some(GameBindingPress::Slots(names))
  };

  assert_eq!(bindings.read(&key(32, true, false)), slots(&["back"]));
  assert_eq!(bindings.read(&key(32, false, false)), None, "let go, nothing");
  assert_eq!(bindings.read(&key(23, true, false)), slots(&["wrist", "belt"]));
  assert_eq!(
    bindings.read(&key(14, true, false)),
    slots(&["legs"]),
    "a player's key alone"
  );
  assert_eq!(bindings.read(&key(30, true, false)), None, "no such action");
  assert!(
    matches!(
      bindings.read(&key(26, true, false)),
      Some(GameBindingPress::Movement(_))
    ),
    "an action of the game's own keeps what it does"
  );
  assert!(issues.is_empty(), "{issues:?}");
}

#[test]
fn a_key_of_the_players_does_their_action_whatever_the_tree_has_on_it() {
  let actions: GameInputActions = create_actions(&[("wpn_1", &["knife"])]);
  let controls: GameControls = GameControls::read(
    "bind wpn_1 k1\nbind forward kW\nbind jump kSPACE\n",
    &actions,
    &mut ConfigIssues::default(),
  );
  let mut input: GameInputSettings = GameInputSettings::default();

  input.bindings.set("forward", Some(String::from("1")));
  input.bindings_secondary.set("wpn_1", Some(String::from("Space")));

  let bindings: GameBindings = GameBindings::new(&controls, &actions, &input);

  assert_eq!(
    bindings.read(&key(30, true, false)),
    movement(MovementInputKind::Action {
      action: MovementAction::Forward,
      is_pressed: true,
    }),
    "before a slot's key of the tree"
  );
  assert_eq!(
    bindings.read(&key(44, true, false)),
    Some(GameBindingPress::Slots(vec![String::from("knife")])),
    "before the game's own of the tree"
  );
}

#[test]
fn tells_of_a_declared_action_with_the_name_of_the_games_own() {
  let mut issues: ConfigIssues = ConfigIssues::default();

  GameInputActions::check(
    &create_input_actions(&[("wpn_3", &["back"]), ("forward", &["legs"])]),
    &mut issues,
  );

  assert_eq!(
    issues
      .iter()
      .map(|issue| issue.section.as_deref())
      .collect::<Vec<Option<&str>>>(),
    [Some("input_action.forward")]
  );
}

#[test]
fn reads_x_rays_key_names_as_sdls() {
  assert_eq!(GameKeyNames::find_sdl_name("kW").as_deref(), Some("W"));
  assert_eq!(GameKeyNames::find_sdl_name("kLSHIFT").as_deref(), Some("Left Shift"));
  assert_eq!(GameKeyNames::find_sdl_name("kNUMPAD7").as_deref(), Some("Keypad 7"));
  assert_eq!(GameKeyNames::find_sdl_name("kF11").as_deref(), Some("F11"));
  assert_eq!(GameKeyNames::find_sdl_name("kGRAVE").as_deref(), Some("Grave"));
  assert_eq!(GameKeyNames::find_sdl_name("mouse1"), None);
  assert_eq!(GameKeyNames::find_sdl_name("kSOMETHING"), None);
}

#[test]
fn leaves_the_mouse_to_the_look_and_reads_losing_focus_as_letting_go() {
  let bindings: GameBindings = GameBindings::default();

  // The mouse turns the control rotation and is never a command.
  assert_eq!(
    bindings.read(&event(PlatformEventKind::MouseMoved {
      position: Some(PlatformPointer { x: 10.0, y: 20.0 }),
      dx: 3.0,
      dy: -2.0,
    })),
    None
  );
  assert_eq!(
    bindings.read(&event(PlatformEventKind::Focused { is_focused: false })),
    movement(MovementInputKind::ReleaseAll)
  );
  assert_eq!(
    bindings.read(&event(PlatformEventKind::Focused { is_focused: true })),
    None
  );
}

#[test]
fn takes_call_of_pripyats_controls_from_a_tree_holding_no_default_controls() {
  let root: PathBuf = GeneratedTree::fill("game/controls-absent", &[("configs/system.ltx", "[actor]\n")]).unwrap();
  let configs: GameConfigs = GameFileSystem::mount(&root).unwrap().open_configs().unwrap();
  let mut issues: ConfigIssues = ConfigIssues::default();
  let controls: GameControls =
    GameControls::of_project(configs.get_project(), &GameInputActions::default(), &mut issues).unwrap();

  assert_eq!(controls, GameControls::default());
  assert!(issues.iter().next().is_none());
}

#[test]
fn binds_the_pause_key_as_x_rays_trees_do() {
  let mut issues: ConfigIssues = ConfigIssues::default();
  let pause: GameInputKey = GameInputKey::Key(PlatformScancode::PAUSE);

  assert_eq!(GameControls::default().get_primary("pause"), Some(pause));
  assert_eq!(
    GameControls::read("bind pause kPAUSE", &GameInputActions::default(), &mut issues).get_primary("pause"),
    Some(pause)
  );
  assert!(issues.is_empty(), "{issues:?}");
  assert_eq!(
    GameBindings::default().read(&PlatformEvent {
      at: Duration::ZERO,
      kind: PlatformEventKind::Key {
        scancode: PlatformScancode::PAUSE,
        is_down: true,
        is_repeat: false,
      },
    }),
    Some(GameBindingPress::Pause)
  );
}
