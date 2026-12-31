//! A new game's firearms take their timings from the hands' motions, and stay untimed when those are missing.

use std::sync::Arc;

use xrf_game_body::fixtures::fixture_skeletons::FixtureSkeletons;
use xrf_game_config::{ConfigIssues, ConfigSource};
use xrf_game_objects::EntityName;
use xrf_game_weapons::{
  HandsMotions, HudMotion, WeaponAction, WeaponConfigs, WeaponDefinitions, WeaponHudConfig, WeaponState,
};

use crate::fixtures::combat_fixtures::{RIFLE_DEFINITIONS, arm, armed_state};
use crate::fixtures::fixture_states::{player_id, static_data_mut};
use crate::fixtures::sync_test_stepper::SyncTestStepper;
use crate::fixtures::text_config_source::TextConfigSource;
use crate::fixtures::weapon_definition_fixtures::read_weapon_definitions;
use crate::spawn::config::game_weapon_configs::GameWeaponConfigs;
use crate::state::game_state::GameState;

const RIFLE: &str = "[wpn_ak74]\nclass = WP_AK74\n";

const HUD: &str = "
[weapon_hud.wpn_ak74_hud]
visual = weapons\\wpn_ak74_hud.ogf
motions.draw.motion = hand_draw
motions.draw.item_motion = wpn_draw
motions.idle.motion = hand_idle
motions.idle.item_motion = wpn_idle
";

fn hands_section() -> String {
  format!("\n[actor_hud_05]\nvisual = {}\n", FixtureSkeletons::VISUAL)
}

fn configs(text: &str) -> TextConfigSource {
  TextConfigSource::new(text, &[])
}

fn definitions(configs: &TextConfigSource) -> Arc<WeaponDefinitions> {
  read_weapon_definitions(configs.get_system(), &format!("{RIFLE_DEFINITIONS}{HUD}"))
}

fn untimed_hud(configs: &TextConfigSource) -> WeaponHudConfig {
  WeaponConfigs::read(
    configs.get_system(),
    &definitions(configs),
    "actor",
    &HandsMotions::default(),
    &mut ConfigIssues::default(),
  )
  .get_hud("wpn_ak74_hud")
  .cloned()
  .expect("the rifle's hud")
}

fn read_hud(configs: &TextConfigSource, skeletons: &FixtureSkeletons) -> WeaponHudConfig {
  GameWeaponConfigs::read(
    configs,
    &definitions(configs),
    "actor",
    skeletons,
    &mut ConfigIssues::default(),
  )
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
fn asks_for_the_hands_models_skeleton_once_and_reports_one_without_motions() {
  let configs: TextConfigSource = configs(&format!("{RIFLE}{}", hands_section()));
  let skeletons: FixtureSkeletons = FixtureSkeletons::of_fixture();
  let mut issues: ConfigIssues = ConfigIssues::default();
  let weapons: WeaponConfigs =
    GameWeaponConfigs::read(&configs, &definitions(&configs), "actor", &skeletons, &mut issues);

  assert!(weapons.get(&EntityName::new("wpn_ak74")).is_some());
  assert_eq!(skeletons.count_reads(), 1);
  assert!(
    issues
      .iter()
      .any(|it| it.to_string().contains("its skeleton holds none"))
  );
}

/// The hands' motion is named `Hand_Draw`; names are lowercased on reading.
#[test]
fn reads_each_hud_motion_by_the_length_rate_end_and_marks_of_the_hands_clip() {
  let configs: TextConfigSource = configs(&format!("{RIFLE}{}", hands_section()));
  let hud: WeaponHudConfig = read_hud(&configs, &FixtureSkeletons::of_hands());

  assert_eq!(
    hud.motions.get_variants(WeaponAction::Draw, None),
    [HudMotion {
      motion: String::from("hand_draw"),
      item_motion: String::from("wpn_draw"),
      speed: 1.0,
      // One second of frames at twice the rate.
      duration: Some(500),
      // Marks use the state's clock, which the rate does not change.
      marks: vec![(String::from("draw"), 200), (String::from("draw"), 400)],
    }]
  );
  assert_eq!(
    hud.motions.get_variants(WeaponAction::Idle, None),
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

/// The rifle's model is the hands' one, by the name with the extension left out, so it has their motions alone.
#[test]
fn a_check_reads_the_models_of_the_huds_and_a_new_game_only_the_hands() {
  let configs: TextConfigSource = configs(&format!("{RIFLE}{}", hands_section()));
  let read = |text: &str| -> Vec<String> {
    let definitions: Arc<WeaponDefinitions> =
      read_weapon_definitions(configs.get_system(), &format!("{RIFLE_DEFINITIONS}{text}"));
    let mut issues: ConfigIssues = ConfigIssues::default();

    GameWeaponConfigs::check(
      &configs,
      &definitions,
      "actor",
      &FixtureSkeletons::of_hands(),
      &mut issues,
    );
    issues
      .iter()
      .filter(|issue| issue.section.as_deref() == Some("weapon_hud.wpn_ak74_hud"))
      .map(ToString::to_string)
      .collect()
  };
  let ours: String = HUD.replace("weapons\\wpn_ak74_hud", FixtureSkeletons::VISUAL);

  assert_eq!(
    read(&ours.replace("wpn_draw", "hand_draw")),
    [
      "definitions [weapon_hud.wpn_ak74_hud] motions.idle.item_motion: 'wpn_idle' is no motion of the weapon's model: \
      the one before it stays"
    ]
  );
  assert_eq!(
    read(HUD),
    [
      "definitions [weapon_hud.wpn_ak74_hud] visual: 'weapons\\wpn_ak74_hud' plays no motion: Not found error: no \
      skeleton for 'weapons\\wpn_ak74_hud'"
    ]
  );

  let skeletons: FixtureSkeletons = FixtureSkeletons::of_hands();

  read_hud(&configs, &skeletons);
  assert_eq!(skeletons.count_reads(), 1);
}

#[test]
fn draws_a_rifle_for_as_long_as_the_hands_clip_plays() {
  let configs: TextConfigSource = configs(&format!("{RIFLE}{}", hands_section()));
  let mut stepper: SyncTestStepper = SyncTestStepper::new(|| {
    let mut game: GameState = armed_state();

    static_data_mut(&mut game).weapons = Arc::new(GameWeaponConfigs::read(
      &configs,
      &definitions(&configs),
      "actor",
      &FixtureSkeletons::of_hands(),
      &mut ConfigIssues::default(),
    ));
    arm(&mut game, (player_id(), 30));

    game
  });
  let find_state = |stepper: &SyncTestStepper| -> Option<WeaponState> {
    let holder = stepper.get_state().world.stores.weapons.holders.get(player_id())?;

    holder.hand.as_ref().map(|hand| hand.state)
  };

  // The first tick equips the rifle; the draw then plays for 500 ms.
  stepper.run([], 1);
  assert_eq!(find_state(&stepper), Some(WeaponState::Showing));
  stepper.run([], 49);
  assert_eq!(find_state(&stepper), Some(WeaponState::Showing));
  stepper.run([], 2);
  assert_eq!(find_state(&stepper), Some(WeaponState::Idle));
}
