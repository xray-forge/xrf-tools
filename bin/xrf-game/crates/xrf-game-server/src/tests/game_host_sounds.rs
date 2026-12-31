//! Distances at which creatures hear a tree's sounds.

use std::sync::Arc;

use xrf_error::XrfResult;
use xrf_game_sound::SoundRangeSource;
use xrf_job::testing::create_test_pool;
use xrf_sound_definition::SoundSettings;
use xrf_sound_xray_import::fixtures::SoundFixture;

use crate::fixtures::fixture_game_server::hosted_tree;
use crate::host::game_host::GameHost;
use crate::load::game_load_progress::GameLoadProgress;
use crate::load::game_load_stage::GameLoadStage;
use crate::load::opening::game_run_host::GameRunHost;

/// Opens the tree called `name` as a run does, with `files` beside a sound whose comment says 90 metres and one that is
/// broken.
fn open_host(name: &str, files: &[(&str, &str)]) -> XrfResult<Arc<GameHost>> {
  let mut shot: SoundFixture = SoundFixture::default();

  shot.parameters.max_ai_distance = 90.0;

  let mut tree: Vec<(&str, Vec<u8>)> = vec![
    ("sounds/weapons/shot.ogg", shot.render_ogg()?),
    ("sounds/weapons/broken.ogg", b"no sound".to_vec()),
  ];

  tree.extend(files.iter().map(|(path, text)| (*path, text.as_bytes().to_vec())));

  GameRunHost::<()>::open(
    &hosted_tree(&format!("host-sounds-{name}"), &tree),
    None,
    &create_test_pool(2),
    &GameLoadProgress::new(&[GameLoadStage::Tree]),
    |_, _| (),
  )
  .map(|(host, ())| host.game)
}

#[test]
fn a_tree_without_rules_is_heard_by_the_comments_of_its_sounds() {
  let host: Arc<GameHost> = open_host("comments", &[]).expect("the tree opens");

  assert_eq!(host.read_range("weapons\\shot").expect("the sound reads"), 90.0);
  assert!(host.read_range("weapons\\broken").is_err());
  assert!(host.read_range("weapons\\missing").is_err());
}

#[test]
fn a_wave_is_heard_by_the_rules_or_by_the_defaults() {
  // It stands for the Ogg beside it. Hearing does not open it, so its contents do not matter.
  const WAVE: (&str, &str) = ("sounds/weapons/shot.wav", "");

  let plain: XrfResult<Arc<GameHost>> = open_host("wave-defaults", &[WAVE]);
  let ruled: XrfResult<Arc<GameHost>> = open_host(
    "wave-rules",
    &[
      WAVE,
      (
        "definitions/sounds/weapons.ltx",
        "[sound_rule.weapons]\ndirectory = weapons\nnoise_distance = 60\n",
      ),
    ],
  );

  for (host, expected) in [(plain, SoundSettings::default().noise_distance), (ruled, 60.0)] {
    let host: Arc<GameHost> = host.expect("the tree opens");

    assert_eq!(host.read_range("weapons\\shot").expect("the sound is found"), expected);
  }
}

#[test]
fn a_tree_with_rules_is_heard_by_them_and_a_sound_it_lacks_is_not() {
  let host: Arc<GameHost> = open_host(
    "rules",
    &[(
      "definitions/sounds/weapons.ltx",
      "[sound_rule.weapons]\ndirectory = weapons\nnoise_distance = 60\n",
    )],
  )
  .expect("the tree opens");

  assert_eq!(host.read_range(" weapons\\shot ").expect("the rule fits"), 60.0);
  assert!(host.read_range("weapons\\missing").is_err());
}

#[test]
fn the_file_beside_a_sound_has_the_last_word() {
  const BESIDE: (&str, &str) = ("sounds/weapons/shot.ltx", "noise_distance = 30\n");

  let without_rules: XrfResult<Arc<GameHost>> = open_host("beside-comment", &[BESIDE]);
  let with_rules: XrfResult<Arc<GameHost>> = open_host(
    "beside-rule",
    &[
      BESIDE,
      (
        "definitions/sounds/weapons.ltx",
        "[sound_rule.weapons]\ndirectory = weapons\n",
      ),
    ],
  );

  for host in [without_rules, with_rules] {
    let host: Arc<GameHost> = host.expect("the tree opens");

    assert_eq!(host.read_range("weapons\\shot").expect("the sound reads"), 30.0);
  }
}

#[test]
fn a_tree_does_not_open_on_a_refused_rule_and_names_every_other_failure_with_it() {
  let refusal: String = open_host(
    "refused",
    &[
      ("definitions/weapons.ltx", "![weapon.wpn_ak47]\nfire.rate = 600\n"),
      ("definitions/sounds/weapons.ltx", "[sound_rule.draw]\nvolume = 0.5\n"),
      ("definitions/models/weapons.ltx", "[model.ak47]\n"),
    ],
  )
  .err()
  .expect("the files are refused")
  .to_string();

  for line in [
    "definitions\\weapons.ltx:1: failure: [weapon.wpn_ak47]",
    "definitions\\sounds\\weapons.ltx:1: failure: [sound_rule.draw]",
    "definitions\\models\\weapons.ltx:1: failure: [model.ak47]",
  ] {
    assert!(refusal.contains(line), "{refusal}");
  }
}
