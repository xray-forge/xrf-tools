//! The firearms a new game reads, timed by the motions of the hands `[actor_hud_05]` names, each state lasting what the
//! hands' model says: left untimed, as though the hands played nothing, where the section, its model or the model's
//! skeleton is missing.

use std::sync::Arc;

use xrf_game_body::fixtures::fixture_skeletons::FixtureSkeletons;
use xrf_game_config::{ConfigIssues, ConfigSource};
use xrf_game_loop::LoopStepper;
use xrf_game_weapons::{HandsMotions, HudMotion, WeaponConfigs, WeaponDefinitions, WeaponHudConfig, WeaponState};

use crate::fixtures::combat_fixtures::{RIFLE_DEFINITIONS, arm, armed_state, run};
use crate::fixtures::fixture_states::{STEP, player_id, static_data_mut};
use crate::fixtures::text_config_source::TextConfigSource;
use crate::fixtures::weapon_definition_fixtures::read_weapon_definitions;
use crate::spawn::config::game_weapon_configs::GameWeaponConfigs;
use crate::state::game_state::GameState;

/// The rifle's section.
const RIFLE: &str = "[wpn_ak74]\nclass = WP_AK74\n";

/// Its hud, naming the hands' draw and idle motions.
const HUD: &str = "
[weapon_hud.wpn_ak74_hud]
visual = weapons\\wpn_ak74_hud.ogf
motions.draw.motion = hand_draw
motions.draw.item_motion = wpn_draw
motions.idle.motion = hand_idle
motions.idle.item_motion = wpn_idle
";

/// The hands `FixtureSkeletons` holds.
fn hands_section() -> String {
  format!("\n[actor_hud_05]\nvisual = {}\n", FixtureSkeletons::VISUAL)
}

/// The configs whose `system.ltx` holds `text`.
fn configs(text: &str) -> TextConfigSource {
  TextConfigSource::new(text, &[])
}

/// The rifle's definition, for the sections of `configs`.
fn definitions(configs: &TextConfigSource) -> WeaponDefinitions {
  read_weapon_definitions(configs.get_system(), &format!("{RIFLE_DEFINITIONS}{HUD}"))
}

/// The rifle's hud as it reads with the hands playing nothing.
fn untimed_hud(configs: &TextConfigSource) -> WeaponHudConfig {
  WeaponConfigs::read(
    configs.get_system(),
    &definitions(configs),
    &HandsMotions::default(),
    &mut ConfigIssues::default(),
  )
  .get_hud("wpn_ak74_hud")
  .cloned()
  .expect("the rifle's hud")
}

fn read_hud(configs: &TextConfigSource, skeletons: &FixtureSkeletons) -> WeaponHudConfig {
  GameWeaponConfigs::read(configs, &definitions(configs), skeletons, &mut ConfigIssues::default())
    .get_hud("wpn_ak74_hud")
    .cloned()
    .expect("the rifle's hud")
}

#[test]
fn leaves_the_firearms_untimed_and_reads_no_skeleton_without_the_hands_section() {
  let configs: TextConfigSource = configs(RIFLE);
  let skeletons: FixtureSkeletons = FixtureSkeletons::of_fixture();

  assert_eq!(read_hud(&configs, &skeletons), untimed_hud(&configs));
  assert_eq!(skeletons.count_reads(), 0);
}

#[test]
fn leaves_the_firearms_untimed_and_reads_no_skeleton_where_the_hands_name_no_model() {
  let configs: TextConfigSource = configs(&format!("{RIFLE}\n[actor_hud_05]\nancor_0 = l_hand\n"));
  let skeletons: FixtureSkeletons = FixtureSkeletons::of_fixture();

  assert_eq!(read_hud(&configs, &skeletons), untimed_hud(&configs));
  assert_eq!(skeletons.count_reads(), 0);
}

#[test]
fn leaves_the_firearms_untimed_where_the_hands_model_has_no_skeleton() {
  let configs: TextConfigSource = configs(&format!("{RIFLE}\n[actor_hud_05]\nvisual = hands\\missing\n"));
  let skeletons: FixtureSkeletons = FixtureSkeletons::of_fixture();

  assert_eq!(read_hud(&configs, &skeletons), untimed_hud(&configs));
  assert_eq!(skeletons.count_reads(), 1, "the model's skeleton is asked for once");
}

#[test]
fn asks_for_the_hands_models_skeleton_once_and_reads_the_firearms() {
  let configs: TextConfigSource = configs(&format!("{RIFLE}{}", hands_section()));
  let skeletons: FixtureSkeletons = FixtureSkeletons::of_fixture();
  let weapons: WeaponConfigs = GameWeaponConfigs::read(
    &configs,
    &definitions(&configs),
    &skeletons,
    &mut ConfigIssues::default(),
  );

  assert!(weapons.get("wpn_ak74").is_some());
  assert_eq!(skeletons.count_reads(), 1);
}

/// The hands write their draw `Hand_Draw`: the library's names are lowered, so the config's `hand_draw` finds it.
#[test]
fn reads_each_hud_motion_by_the_length_rate_end_and_marks_of_the_hands_clip() {
  let configs: TextConfigSource = configs(&format!("{RIFLE}{}", hands_section()));
  let hud: WeaponHudConfig = read_hud(&configs, &FixtureSkeletons::of_hands());

  assert_eq!(
    hud.motions.get_variants("anm_show"),
    [HudMotion {
      motion: String::from("hand_draw"),
      item_motion: String::from("wpn_draw"),
      speed: 1.0,
      // A second of frames at twice the rate.
      duration: Some(500),
      // Where each interval opens, by the state's own clock: the rate does not move a mark.
      marks: vec![(String::from("draw"), 200), (String::from("draw"), 400)],
    }]
  );
  assert_eq!(
    hud.motions.get_variants("anm_idle"),
    [HudMotion {
      motion: String::from("hand_idle"),
      item_motion: String::from("wpn_idle"),
      speed: 1.0,
      duration: None,
      marks: Vec::new(),
    }],
    "a loop ends no state"
  );
}

#[test]
fn draws_a_rifle_for_as_long_as_the_hands_clip_plays() {
  let configs: TextConfigSource = configs(&format!("{RIFLE}{}", hands_section()));
  let mut game: GameState = armed_state();

  static_data_mut(&mut game).weapons = Arc::new(GameWeaponConfigs::read(
    &configs,
    &definitions(&configs),
    &FixtureSkeletons::of_hands(),
    &mut ConfigIssues::default(),
  ));
  arm(&mut game, (player_id(), 30));

  let mut stepper: LoopStepper<GameState> = LoopStepper::new(STEP, game);
  let find_state = |stepper: &LoopStepper<GameState>| -> Option<WeaponState> {
    let holder = stepper.get_state().world.stores.weapons.holders.get(player_id())?;

    holder.hand.as_ref().map(|hand| hand.state)
  };

  // The first tick takes the rifle in hand; the draw then plays its 500 ms.
  run(&mut stepper, Vec::new(), 1);
  assert_eq!(find_state(&stepper), Some(WeaponState::Showing));
  run(&mut stepper, Vec::new(), 49);
  assert_eq!(find_state(&stepper), Some(WeaponState::Showing));
  run(&mut stepper, Vec::new(), 2);
  assert_eq!(find_state(&stepper), Some(WeaponState::Idle));
}
