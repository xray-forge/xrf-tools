//! Main menu: its buttons, its difficulties, and Start and New game, which leave to the tree's definitions what the
//! menu does not pick.

use std::sync::Arc;

use xrf_game_command::CommandDeclaration;
use xrf_game_console::ConsoleReply;
use xrf_game_overlay::OverlayImages;
use xrf_game_server::{GameServerEffect, GameStartCommand};
use xrf_game_state::fixtures::definition_fixtures::read_definitions;
use xrf_game_state::fixtures::difficulty_fixtures::{DIFFICULTIES, choose_presets};
use xrf_game_state::{GameDefinitions, GameRules};
use xrf_game_ui::{UiMainMenuItem, UiMainMenuRequest};

use crate::console::game_console::GameConsole;
use crate::fixtures::fixture_console::run_line;
use crate::screen::game_main_menu::GameMainMenu;
use crate::screen::game_main_menu_source::GameMainMenuSource;
use crate::tests::fixtures::console;
use crate::view::game_camera_manager::GameCameraManager;

#[derive(Debug, PartialEq)]
struct Filled {
  labels: Vec<String>,
  start: String,
}

fn fill(menu: &mut GameMainMenu, is_over_game: bool) -> Filled {
  fill_with(menu, is_over_game, None, None)
}

fn fill_with(
  menu: &mut GameMainMenu,
  is_over_game: bool,
  definitions: Option<&GameDefinitions>,
  rules: Option<&GameRules>,
) -> Filled {
  menu.fill(&GameMainMenuSource {
    is_over_game,
    definitions,
    rules,
    is_replaying: false,
    saves: None,
    images: &OverlayImages::new(&egui::Context::default()),
  });

  let items: &[UiMainMenuItem] = menu.lend().0.get_items();

  Filled {
    labels: items.iter().map(|item| item.label.clone()).collect(),
    start: items
      .iter()
      .find_map(|item| match &item.request {
        UiMainMenuRequest::Line(line) if line.starts_with(GameStartCommand::NAME) => Some(line.clone()),
        _ => None,
      })
      .expect("the menu starts a game"),
  }
}

/// Lists the difficulties `menu` shows, each with its preset and values.
fn list_difficulties(menu: &mut GameMainMenu) -> Vec<(String, String, Vec<String>)> {
  menu
    .lend()
    .0
    .get_difficulties()
    .iter()
    .map(|row| (row.name.clone(), row.preset.clone(), row.values.clone()))
    .collect()
}

/// Clicks `preset` of `difficulty` and returns the lines that asks for.
fn pick(menu: &mut GameMainMenu, is_over_game: bool, difficulty: &str, preset: &str) -> Vec<String> {
  menu.lend().0.ask(UiMainMenuRequest::Preset {
    difficulty: String::from(difficulty),
    preset: String::from(preset),
  });

  menu.take_asked(is_over_game)
}

fn row(name: &str, preset: &str, value: &str) -> (String, String, Vec<String>) {
  (String::from(name), String::from(preset), vec![String::from(value)])
}

#[test]
fn starts_a_new_game_at_the_presets_picked_and_shows_their_values() {
  let mut menu: GameMainMenu = GameMainMenu::default();
  let definitions: GameDefinitions = read_definitions(&format!(
    "{DIFFICULTIES}\n[new_game.default]\ndifficulties.survival = {{ difficulty = my_mod.survival, preset = easy }}\n"
  ));

  assert_eq!(fill(&mut menu, false).start, "start");
  assert!(
    list_difficulties(&mut menu).is_empty(),
    "none before the definitions are read"
  );

  assert_eq!(fill_with(&mut menu, false, Some(&definitions), None).start, "start");
  assert_eq!(
    list_difficulties(&mut menu),
    [
      row("gameplay", "stalker", "death_loot = default"),
      row("my_mod.survival", "easy", "damage_dealt = 1.5"),
    ],
    "what the new game's definition starts at"
  );

  assert!(pick(&mut menu, false, "my_mod.survival", "hard").is_empty());
  assert_eq!(
    fill_with(&mut menu, false, Some(&definitions), None).start,
    "start difficulties=my_mod.survival:hard"
  );
  assert_eq!(
    list_difficulties(&mut menu)[1],
    row("my_mod.survival", "hard", "damage_dealt = 0.8")
  );

  assert!(pick(&mut menu, false, "gameplay", "master").is_empty());
  assert_eq!(
    fill_with(&mut menu, false, Some(&definitions), None).start,
    "start difficulties=gameplay:master difficulties=my_mod.survival:hard"
  );

  pick(&mut menu, false, "my_mod.survival", "easy");
  pick(&mut menu, false, "gameplay", "stalker");
  assert_eq!(fill_with(&mut menu, false, Some(&definitions), None).start, "start");
}

#[test]
fn shows_what_the_running_game_plays() {
  let mut menu: GameMainMenu = GameMainMenu::default();
  let definitions: GameDefinitions = read_definitions(DIFFICULTIES);
  let mut rules: GameRules = choose_presets(&[("gameplay", "stalker"), ("my_mod.survival", "hard")]);

  rules
    .difficulties
    .get_mut("my_mod.survival")
    .expect("chosen")
    .values
    .insert(String::from("damage_dealt"), String::from("0.65"));

  assert_eq!(
    fill_with(&mut menu, true, Some(&definitions), Some(&rules)).start,
    "start difficulties=my_mod.survival:hard"
  );
  assert_eq!(
    list_difficulties(&mut menu),
    [
      row("gameplay", "stalker", "death_loot = default"),
      row("my_mod.survival", "hard", "damage_dealt = 0.65 (by hand)"),
    ]
  );
  fill_with(&mut menu, true, Some(&definitions), None);
  assert!(
    list_difficulties(&mut menu).is_empty(),
    "none before the loop published the game's rules"
  );
}

#[test]
fn starts_the_default_new_game_from_a_menu_without_a_game_and_over_one() {
  let mut menu: GameMainMenu = GameMainMenu::default();

  for (is_over_game, labels) in [
    (false, vec!["Start", "Load last save", "Saves", "Quit"]),
    (
      true,
      vec!["Resume", "New game", "Load last save", "Saves", "Stop game", "Quit"],
    ),
  ] {
    assert_eq!(
      fill(&mut menu, is_over_game),
      Filled {
        labels: labels.into_iter().map(String::from).collect(),
        start: String::from("start"),
      }
    );
  }
}

#[test]
fn runs_its_start_through_the_console_choosing_nothing() {
  let mut console: GameConsole = console();
  let camera_manager: Arc<GameCameraManager> = Arc::new(GameCameraManager::default());
  let start: String = fill(&mut GameMainMenu::default(), false).start;
  let ConsoleReply::Now(answer) = run_line(&mut console, None, &camera_manager, &start) else {
    panic!("'{start}' answers at once");
  };

  assert!(!answer.is_failed, "{start}: {answer:?}");
  assert!(matches!(
    console.take_server_effects().as_slice(),
    [GameServerEffect::Start { options }] if options.difficulties.is_empty() && options.game.is_none()
  ));
}

#[test]
fn awaits_a_preset_picked_over_a_game_and_sends_it_once_the_menu_closes() {
  let mut menu: GameMainMenu = GameMainMenu::default();
  let definitions: GameDefinitions = read_definitions(DIFFICULTIES);
  let rules: GameRules = choose_presets(&[("gameplay", "stalker"), ("my_mod.survival", "normal")]);
  let awaited: (String, String, Vec<String>) = (
    String::from("gameplay"),
    String::from("master"),
    vec![
      String::from("death_loot = master"),
      String::from("from the moment the game goes on"),
    ],
  );
  let played: (String, String, Vec<String>) = row("gameplay", "stalker", "death_loot = default");

  fill_with(&mut menu, true, Some(&definitions), Some(&rules));
  assert!(pick(&mut menu, true, "gameplay", "master").is_empty());
  assert_eq!(
    fill_with(&mut menu, true, Some(&definitions), Some(&rules)).start,
    "start difficulties=gameplay:master",
    "a new game is at what is shown"
  );
  assert_eq!(list_difficulties(&mut menu)[0], awaited);

  pick(&mut menu, true, "gameplay", "stalker");
  fill_with(&mut menu, true, Some(&definitions), Some(&rules));
  assert_eq!(list_difficulties(&mut menu)[0], played, "picked back");
  assert!(menu.close(false, false).is_empty());

  pick(&mut menu, true, "gameplay", "master");
  assert_eq!(menu.close(false, false), ["rules difficulty gameplay master"]);
  assert!(menu.close(false, false).is_empty(), "sent once");
  fill_with(
    &mut menu,
    true,
    Some(&definitions),
    Some(&choose_presets(&[
      ("gameplay", "master"),
      ("my_mod.survival", "normal"),
    ])),
  );
  assert_eq!(
    list_difficulties(&mut menu)[0],
    row("gameplay", "master", "death_loot = master")
  );
}

#[test]
fn keeps_a_preset_sent_to_a_game_still_held_as_awaited() {
  let mut menu: GameMainMenu = GameMainMenu::default();
  let definitions: GameDefinitions = read_definitions(DIFFICULTIES);
  let rules: GameRules = choose_presets(&[("gameplay", "stalker"), ("my_mod.survival", "normal")]);

  fill_with(&mut menu, true, Some(&definitions), Some(&rules));
  pick(&mut menu, true, "gameplay", "master");
  assert_eq!(menu.close(false, true).len(), 1);
  assert!(menu.close(false, true).is_empty());

  fill_with(&mut menu, true, Some(&definitions), Some(&rules));
  assert_eq!(list_difficulties(&mut menu)[0].1, "master");

  // The game will take the first pick, so going back needs a line too.
  pick(&mut menu, true, "gameplay", "stalker");
  assert_eq!(menu.close(false, true), ["rules difficulty gameplay stalker"]);
}

#[test]
fn forgets_a_preset_picked_over_a_game_that_a_load_replaces() {
  let mut menu: GameMainMenu = GameMainMenu::default();
  let definitions: GameDefinitions = read_definitions(DIFFICULTIES);
  let rules: GameRules = choose_presets(&[("gameplay", "stalker"), ("my_mod.survival", "normal")]);

  fill_with(&mut menu, true, Some(&definitions), Some(&rules));
  pick(&mut menu, true, "gameplay", "master");

  assert!(menu.close(true, true).is_empty(), "the loaded game is not told");

  fill_with(&mut menu, true, Some(&definitions), Some(&rules));
  assert_eq!(list_difficulties(&mut menu)[0].1, "stalker");
  assert!(menu.close(false, false).is_empty());
}

#[test]
fn keeps_no_preset_picked_over_a_replay_which_refuses_it() {
  let mut menu: GameMainMenu = GameMainMenu::default();
  let definitions: GameDefinitions = read_definitions(DIFFICULTIES);
  let rules: GameRules = choose_presets(&[("gameplay", "stalker"), ("my_mod.survival", "normal")]);
  let images: OverlayImages = OverlayImages::new(&egui::Context::default());
  let source: GameMainMenuSource<'_> = GameMainMenuSource {
    is_over_game: true,
    definitions: Some(&definitions),
    rules: Some(&rules),
    is_replaying: true,
    saves: None,
    images: &images,
  };

  menu.fill(&source);
  assert_eq!(
    pick(&mut menu, true, "gameplay", "master").len(),
    1,
    "the console tells why it is refused"
  );
  menu.fill(&source);
  assert_eq!(list_difficulties(&mut menu)[0].1, "stalker");
}
