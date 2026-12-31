//! Player's HUD: the crosshair, the weapon readout, and the condition bars with the effects.

use xrf_game_config::{ConfigFile, ConfigIssues};
use xrf_game_objects::EntityName;
use xrf_game_state::fixtures::fixture_states;
use xrf_game_state::{GameConditionModel, GameEffectModel, GameHandFrame, GameQuickModel, GameWeaponModel};
use xrf_game_ui::{UiCrosshair, UiHud};
use xrf_math::glam::Vec4;

use crate::hud::game_crosshair_config::GameCrosshairConfig;
use crate::hud::game_hud::GameHud;
use crate::hud::game_hud_frame::GameHudFrame;
use crate::hud::game_hud_part::GameHudPart;
use crate::hud::game_hud_visibility::GameHudVisibility;

fn of_weapon<'a>(hand: &'a GameHandFrame, weapon: &'a GameWeaponModel) -> GameHudFrame<'a> {
  GameHudFrame {
    hand: Some(hand),
    weapon: Some(weapon),
    ..GameHudFrame::default()
  }
}

fn of_condition(condition: &GameConditionModel) -> GameHudFrame<'_> {
  GameHudFrame {
    condition: Some(condition),
    ..GameHudFrame::default()
  }
}

fn read(text: &str) -> (GameCrosshairConfig, Vec<String>) {
  let file: ConfigFile = ConfigFile::parse("system.ltx", text).expect("the config reads");
  let mut issues: ConfigIssues = ConfigIssues::default();
  let config: GameCrosshairConfig = GameCrosshairConfig::read(
    &mut file
      .read_section(GameCrosshairConfig::SECTION, &mut issues)
      .expect("[hud_cursor]"),
  );

  (config, issues.iter().map(ToString::to_string).collect())
}

#[test]
fn reads_the_crosshair_and_keeps_the_defaults_for_what_does_not_read() {
  let (config, issues): (GameCrosshairConfig, Vec<String>) =
    read("[hud_cursor]\ncross_length = 0.002\nmin_radius = 0.01\nmax_radius = 0.1\ncross_color = 1,0,0,1\n");

  assert_eq!(
    config,
    GameCrosshairConfig {
      length: 0.002,
      min_radius: 0.01,
      max_radius: 0.1,
      color: Vec4::new(1.0, 0.0, 0.0, 1.0),
    }
  );
  assert!(issues.is_empty(), "{issues:?}");

  let (config, issues): (GameCrosshairConfig, Vec<String>) =
    read("[hud_cursor]\ncross_length = 0.002\nmin_radius = 0\nmax_radius = 0\ncross_color = 1,0,0\n");

  assert_eq!(config.color, GameCrosshairConfig::default().color);
  assert_eq!(
    issues,
    vec!["system.ltx [hud_cursor] cross_color: '1,0,0' is not four numbers"]
  );
}

// With a half-width tangent of 1, sin(dispersion) spans half that share of the width. X-Ray adds the narrowest gap to
// the clamped one, so the smallest shown gap is twice the narrowest.
#[test]
fn opens_the_gap_by_the_dispersion_through_the_lens_plus_its_narrowest() {
  let gap = |min_radius: f32, max_radius: f32, dispersion: f32| -> f32 {
    GameCrosshairConfig {
      min_radius,
      max_radius,
      ..GameCrosshairConfig::default()
    }
    .get_radius(dispersion, 1.0)
  };
  let wide: f32 = 0.1_f32.asin();

  assert_eq!(gap(0.0, 0.0, wide), 0.0, "no room to open");
  assert_eq!(gap(0.01, 0.1, 0.0), 0.02);
  assert!((gap(0.0, 1.0, wide) - 0.05).abs() < 1e-6);
  assert!((gap(0.01, 1.0, wide) - 0.06).abs() < 1e-6);
  assert_eq!(gap(0.0, 0.02, wide), 0.02, "clamped at the widest");
  // X-Ray's clamp applies the low bound first, which decides the result when the bounds are swapped.
  assert_eq!(gap(0.01, 0.0, 0.0), 0.02);
  assert_eq!(gap(0.01, 0.0, wide), 0.01);
}

#[test]
fn shows_the_crosshair_and_the_rounds_fire_mode_and_ammo_of_the_drawn_firearm() {
  let config: GameCrosshairConfig = GameCrosshairConfig::default();
  let hand: GameHandFrame = fixture_states::drawn_rifle();
  let create =
    |fire_mode: Option<i8>| GameHud::create(of_weapon(&hand, &fixture_states::loaded_rifle(fire_mode)), &config, 1.0);

  assert_eq!(
    create(Some(-1)),
    Some(UiHud {
      crosshair: Some(UiCrosshair {
        radius: 0.0,
        length: 0.001,
        color: [179, 179, 179, 128],
      }),
      readout: vec![String::from("27/90 A"), String::from("ammo_5_45x39_fmj")],
      ..UiHud::default()
    })
  );
  assert_eq!(
    create(Some(3)).map(|hud| hud.readout),
    Some(vec![String::from("27/90 3"), String::from("ammo_5_45x39_fmj")])
  );
  assert_eq!(
    create(None).map(|hud| hud.readout),
    Some(vec![String::from("27/90"), String::from("ammo_5_45x39_fmj")])
  );
}

#[test]
fn shows_how_many_are_left_to_throw_and_how_far_a_throw_is_charged() {
  let config: GameCrosshairConfig = GameCrosshairConfig::default();
  let weapon: GameWeaponModel = GameWeaponModel {
    rounds: 0,
    magazine_size: 0,
    carried: 3,
    ammo: Some(EntityName::new("grenade_f1")),
    ..fixture_states::loaded_rifle(None)
  };
  let mut hand: GameHandFrame = fixture_states::drawn_rifle();
  let hud: UiHud = GameHud::create(of_weapon(&hand, &weapon), &config, 1.0).expect("a HUD");

  assert_eq!(hud.readout, ["3", "grenade_f1"]);
  assert!(hud.bars.is_empty());

  hand.throw_charge = Some(0.25);

  let hud: UiHud = GameHud::create(of_weapon(&hand, &weapon), &config, 1.0).expect("a HUD");

  assert_eq!(
    hud
      .bars
      .iter()
      .map(|bar| (bar.name.as_str(), bar.share))
      .collect::<Vec<(&str, f32)>>(),
    [("throw", 0.25)]
  );
}

#[test]
fn hides_the_crosshair_down_the_sights_and_shows_nothing_with_no_firearm_drawn() {
  let config: GameCrosshairConfig = GameCrosshairConfig::default();
  let mut aimed: GameHandFrame = fixture_states::drawn_rifle();
  let loaded: GameWeaponModel = fixture_states::loaded_rifle(None);

  aimed.hand.is_aiming = true;

  assert_eq!(
    GameHud::create(of_weapon(&aimed, &loaded), &config, 1.0).map(|hud| hud.crosshair),
    Some(None)
  );
  assert_eq!(
    GameHud::create(
      GameHudFrame {
        weapon: Some(&loaded),
        ..GameHudFrame::default()
      },
      &config,
      1.0
    ),
    None,
    "a model standing a tick past the firearm put away shows nothing"
  );
  assert_eq!(GameHud::create(GameHudFrame::default(), &config, 1.0), None);
}

#[test]
fn shows_the_players_condition_as_bars_under_its_lasting_effects_health_marked_while_bleeding() {
  let config: GameCrosshairConfig = GameCrosshairConfig::default();
  let condition: GameConditionModel = GameConditionModel {
    health: 0.5,
    power: 1.0,
    satiety: 0.25,
    radiation: 0.0,
    bleeding: 0.02,
    effects: vec![
      GameEffectModel {
        key: String::from("bread_boost_health_restore"),
        remaining: Some(5),
        stacks: 1,
      },
      GameEffectModel {
        key: String::from("vodka_boost_radiation_restore"),
        remaining: None,
        stacks: 2,
      },
    ],
  };
  let hud: UiHud = GameHud::create(of_condition(&condition), &config, 1.0).expect("a HUD");
  let bars: Vec<(&str, f32, Option<&str>)> = hud
    .bars
    .iter()
    .map(|bar| (bar.name.as_str(), bar.share, bar.mark.as_deref()))
    .collect();

  assert_eq!(hud.crosshair, None, "no firearm drawn");
  assert_eq!(
    bars,
    vec![
      ("health", 0.5, Some("bleeding")),
      ("stamina", 1.0, None),
      ("satiety", 0.25, None),
      ("radiation", 0.0, None),
    ]
  );
  assert_eq!(
    hud.effects,
    vec![
      String::from("bread_boost_health_restore 5 s"),
      String::from("vodka_boost_radiation_restore x2"),
    ]
  );

  let seeping: GameConditionModel = GameConditionModel {
    bleeding: 0.005,
    ..condition
  };
  let hud: UiHud = GameHud::create(of_condition(&seeping), &config, 1.0).expect("a HUD");

  assert_eq!(hud.bars[0].mark, None, "under the mark");
}

#[test]
fn shows_each_quick_slot_naming_an_item_by_its_number_and_count_even_with_none_left() {
  let config: GameCrosshairConfig = GameCrosshairConfig::default();
  let quick = |slot: u8, entity: &str, count: usize| GameQuickModel {
    slot,
    entity: EntityName::new(entity),
    count,
  };
  let slots: [GameQuickModel; 2] = [quick(1, "medkit", 2), quick(4, "bread", 0)];
  let frame: GameHudFrame<'_> = GameHudFrame {
    quick: &slots,
    ..GameHudFrame::default()
  };

  assert_eq!(
    GameHud::create(frame, &config, 1.0).map(|hud| hud.quick),
    Some(vec![String::from("1 medkit x2"), String::from("4 bread x0")])
  );
}

#[test]
fn leaves_out_the_crosshair_or_every_indicator_hidden_the_hands_being_no_part_of_what_it_paints() {
  let config: GameCrosshairConfig = GameCrosshairConfig::default();
  let hand: GameHandFrame = fixture_states::drawn_rifle();
  let weapon: GameWeaponModel = fixture_states::loaded_rifle(None);
  let condition: GameConditionModel = GameConditionModel {
    health: 1.0,
    power: 1.0,
    satiety: 1.0,
    radiation: 0.0,
    bleeding: 0.0,
    effects: vec![GameEffectModel {
      key: String::from("vodka_boost_radiation_restore"),
      remaining: None,
      stacks: 1,
    }],
  };
  let quick: [GameQuickModel; 1] = [GameQuickModel {
    slot: 1,
    entity: EntityName::new("medkit"),
    count: 1,
  }];
  let frame: GameHudFrame<'_> = GameHudFrame {
    hand: Some(&hand),
    weapon: Some(&weapon),
    condition: Some(&condition),
    quick: &quick,
    is_crosshair_hidden: false,
  };
  let create = |hidden: &[GameHudPart]| -> Option<UiHud> {
    let visibility: GameHudVisibility = GameHudVisibility::default();

    visibility.set_shown(hidden, false);

    GameHud::create(frame.leave_hidden(&visibility), &config, 1.0)
  };
  let whole: UiHud = create(&[]).expect("a HUD");

  assert!(whole.crosshair.is_some());
  assert!(!whole.readout.is_empty() && !whole.bars.is_empty() && !whole.effects.is_empty() && !whole.quick.is_empty());
  assert_eq!(create(&[GameHudPart::Weapon]).as_ref(), Some(&whole));
  assert_eq!(
    create(&[GameHudPart::Indicators]),
    Some(UiHud {
      crosshair: whole.crosshair,
      ..UiHud::default()
    })
  );
  assert_eq!(
    create(&[GameHudPart::Crosshair]),
    Some(UiHud {
      crosshair: None,
      ..whole
    })
  );
  assert_eq!(create(&GameHudPart::ALL), None);
}
