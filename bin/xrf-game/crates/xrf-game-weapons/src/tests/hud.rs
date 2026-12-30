use xrf_collections::BTreeMap;
use xrf_game_config::{ConfigIssues, Severity};

use crate::config::weapon_configs::WeaponConfigs;
use crate::definition::hud_motion_definition::HudMotionDefinition;
use crate::definition::weapon_hud_definition::WeaponHudDefinition;
use crate::definition::weapon_hud_motions_definition::WeaponHudMotionsDefinition;
use crate::hud::hands_motions::HandsMotions;
use crate::hud::hud_motion::HudMotion;
use crate::hud::hud_motions::HudMotions;
use crate::hud::weapon_action::WeaponAction;
use crate::hud::weapon_hud_config::WeaponHudConfig;
use crate::hud::weapon_hud_placement::WeaponHudPlacement;
use crate::tests::fixtures::{RIFLE_HUD, configs, motion};

#[test]
fn a_motion_holding_at_its_end_lasts_its_length_over_the_rates_less_its_early_end() {
  let configs: WeaponConfigs = configs();
  let motions: &HudMotions = &configs.get_hud(RIFLE_HUD).expect("read").motions;
  let reload: &[HudMotion] = motions.get_variants(WeaponAction::Reload, None);

  assert_eq!(reload.len(), 2, "the base and its second variant");
  assert_eq!(
    reload[0],
    HudMotion {
      motion: String::from("hand_reload"),
      item_motion: String::from("wpn_reload"),
      speed: 2.0,
      duration: Some(1400),
      marks: vec![(String::from("reload"), 1250)],
    }
  );
  assert_eq!(reload[1].motion, "hand_reload2");
  assert_eq!(reload[1].duration, Some(650));
  assert_eq!(motions.get_variants(WeaponAction::Shot, None)[0].duration, Some(200));
}

#[test]
fn a_loop_never_ends_and_a_missing_base_plays_the_lowered_hands() {
  let configs: WeaponConfigs = configs();
  let motions: &HudMotions = &configs.get_hud(RIFLE_HUD).expect("read").motions;

  assert_eq!(motions.get_variants(WeaponAction::Idle, None)[0].duration, None);
  assert_eq!(
    motions
      .get_variants(WeaponAction::Aim, None)
      .first()
      .map(|it| (it.motion.as_str(), it.item_motion.as_str())),
    Some(("hand_idle_doun", "hand_idle_doun"))
  );
  assert!(motions.get_variants(WeaponAction::ReloadJammed, None).is_empty());
}

#[test]
fn a_motion_the_hands_lack_is_a_warning_with_the_fallback_and_a_failure_without_it() {
  let motion_of = |name: &str| {
    Some(HudMotionDefinition {
      motion: String::from(name),
      item_motion: None,
      speed: 1.0,
      early_end: 0.0,
    })
  };
  let hud: WeaponHudDefinition = WeaponHudDefinition {
    visual: String::from("hud"),
    placement: WeaponHudPlacement::default(),
    fire_point: None,
    motions: WeaponHudMotionsDefinition {
      draw: motion_of("hand_none"),
      idle: motion_of("hand_idle"),
      ..WeaponHudMotionsDefinition::default()
    },
    empty_motions: WeaponHudMotionsDefinition::default(),
    last_round_motions: WeaponHudMotionsDefinition::default(),
    is_full_shot_motion: true,
  };
  let read = |hands: &[&str]| -> Vec<(String, Severity)> {
    let hands: HandsMotions = HandsMotions::new(hands.iter().map(|name| (String::from(*name), motion(1.0, true))));
    let mut issues: ConfigIssues = ConfigIssues::default();

    WeaponHudConfig::of_definition("wpn_hud", &hud, &hands, &mut issues);
    issues.iter().map(|issue| (issue.to_string(), issue.severity)).collect()
  };
  let missing: &str = "definitions [weapon_hud.wpn_hud] motions.draw.motion: 'hand_none' is no motion the hands play";

  assert_eq!(read(&["hand_idle"]), [(String::from(missing), Severity::Failure)]);
  assert_eq!(
    read(&["hand_idle", "hand_idle_doun"]),
    [(format!("{missing}: 'hand_idle_doun' plays"), Severity::Warning)]
  );
  assert_eq!(read(&[]), [], "hands that did not read are an issue of their own");
}

#[test]
fn a_motion_for_the_rounds_loaded_goes_before_the_motion_of_any_count() {
  let motions = |actions: &[WeaponAction]| -> BTreeMap<WeaponAction, Vec<HudMotion>> {
    actions.iter().map(|action| (*action, Vec::new())).collect()
  };
  let hud: HudMotions = HudMotions::new(
    motions(&[WeaponAction::Shot, WeaponAction::ShotAimed]),
    BTreeMap::from([(1, motions(&[WeaponAction::Shot]))]),
  );
  let aimed: [WeaponAction; 2] = [WeaponAction::ShotAimed, WeaponAction::Shot];

  assert_eq!(hud.find(&aimed, 5), Some((WeaponAction::ShotAimed, None)));
  assert_eq!(
    hud.find(&aimed, 1),
    Some((WeaponAction::Shot, Some(1))),
    "the last shot shows, though not aimed"
  );
  assert_eq!(hud.find(&[WeaponAction::Reload], 1), None);
}
