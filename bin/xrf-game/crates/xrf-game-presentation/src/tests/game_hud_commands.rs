//! `hud`: what of the HUD shows, told and set by its parts, with a game and without one, in every run.

use std::collections::BTreeSet;

use xrf_game_loop::LoopSession;
use xrf_game_settings::GameSettings;

use crate::hud::game_hud_part::GameHudPart;
use crate::tests::fixtures::Played;

/// The lines `line` answers, without what each part holds.
fn run(played: &mut Played, line: &str) -> Vec<String> {
  let answer = played.run(line);

  assert!(!answer.is_failed, "{answer:?}");

  answer
    .lines
    .iter()
    .map(|line| line.split(" - ").next().map(String::from).unwrap_or_default())
    .collect()
}

#[test]
fn hud_tells_switches_and_sets_one_part_or_all_of_them() {
  let mut played: Played = Played::running(LoopSession::default());

  // A release run's player has it too.
  played.is_release = true;

  assert_eq!(
    run(&mut played, "hud"),
    ["hud indicators on", "hud crosshair on", "hud weapon on"]
  );
  assert_eq!(run(&mut played, "hud weapon"), ["hud weapon off"]);
  assert_eq!(
    played.hud_visibility.get_hidden(),
    BTreeSet::from([GameHudPart::Weapon])
  );
  assert_eq!(run(&mut played, "hud weapon"), ["hud weapon on"]);
  assert_eq!(run(&mut played, "hud crosshair off"), ["hud crosshair off"]);
  assert_eq!(run(&mut played, "hud crosshair off"), ["hud crosshair off"]);
  assert_eq!(
    run(&mut played, "hud"),
    ["hud indicators on", "hud crosshair off", "hud weapon on"],
    "telling changes nothing"
  );
  assert_eq!(
    run(&mut played, "hud off"),
    ["hud indicators off", "hud crosshair off", "hud weapon off"]
  );
  assert_eq!(
    run(&mut played, "hud on"),
    ["hud indicators on", "hud crosshair on", "hud weapon on"]
  );
  assert!(played.run("hud minimap off").is_failed);
  assert!(played.run("hud weapon maybe").is_failed);
  assert!(
    played.hud_visibility.get_hidden().is_empty(),
    "a refused line hides nothing"
  );
}

#[test]
fn hud_is_set_with_no_game() {
  let mut stopped: Played = Played::new(GameSettings::default(), Vec::new());

  assert_eq!(run(&mut stopped, "hud indicators off"), ["hud indicators off"]);
  assert_eq!(
    stopped.hud_visibility.get_hidden(),
    BTreeSet::from([GameHudPart::Indicators])
  );
}
