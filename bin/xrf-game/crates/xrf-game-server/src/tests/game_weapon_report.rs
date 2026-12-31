//! Lines of the `weapon` read.

use std::f32::consts::FRAC_PI_4;

use xrf_game_attributes::ModifierOperation;
use xrf_game_contract::{DamageTypeKind, StrikeHit, StrikeReach};
use xrf_game_definition::{DefinitionReference, DefinitionValue};
use xrf_game_objects::{EntityName, ObjectId};
use xrf_game_state::fixtures::fixture_states;
use xrf_game_state::{GameHandFrame, GameWeaponModel};
use xrf_game_weapons::{
  ActiveSight, WeaponAction, WeaponAttack, WeaponHandThrow, WeaponLaunch, WeaponMotionPlay, WeaponSight,
  WeaponSightZoom, WeaponState, WeaponStrike, WeaponThrow, WeaponThrowCharge,
};
use xrf_math::glam::Vec3;

use crate::read::inspect::game_inspect_relative::GameInspectRelative;
use crate::read::weapon::game_attack_reading::GameAttackReading;
use crate::read::weapon::game_attack_source_reading::GameAttackSourceReading;
use crate::read::weapon::game_attack_value_reading::GameAttackValueReading;
use crate::read::weapon::game_weapon_report::GameWeaponReport;

#[test]
fn says_the_drawn_firearms_state_motion_in_milliseconds_rounds_ammo_and_recoil() {
  let mut hand: GameHandFrame = fixture_states::drawn_rifle();

  hand.now = 1_300_000;
  hand.dispersion = 1.5_f32.to_radians();
  hand.hand.state = WeaponState::Reload;
  hand.hand.is_aiming = true;
  hand.hand.motion = Some(WeaponMotionPlay {
    action: WeaponAction::Reload,
    rounds: Some(0),
    variant: 0,
    started: 1_000_000,
    end: Some(3_500_000),
    state: WeaponState::Reload,
    mark: None,
  });
  hand.sight = Some(ActiveSight {
    sight: WeaponSight {
      magnification: 8.0,
      zoom: Some(WeaponSightZoom {
        least_magnification: 2.0,
        steps: 2,
      }),
    },
    item: Some(ObjectId::of_index(9)),
    magnification: 4.0,
    raise_time: 0.2,
  });

  let report: GameWeaponReport = GameWeaponReport {
    hand,
    weapon: fixture_states::loaded_rifle(Some(-1)),
    recoil: (0.5_f32.to_radians(), (-0.25_f32).to_radians()),
    launch: Some((
      EntityName::new("vog"),
      WeaponLaunch {
        speed: 32.0,
        is_drop_compensated: true,
      },
    )),
    throw: None,
    strike: None,
    second_strike: None,
    is_suppressed: true,
    sight_entity: Some(EntityName::new("scope")),
    attack: Some(GameAttackReading {
      kind: "gun",
      is_second: false,
      is_in_use: true,
      attachment: None,
      ammo: Some(String::from("ammo_ap")),
      pellets: Some(8),
      projectile: None,
      jam_chance: Some(0.0125),
      condition_lost: Some(0.0012),
      values: vec![
        GameAttackValueReading {
          name: "weapon_hit_power",
          unit: None,
          base: 0.5,
          value: 0.484,
          sources: vec![
            GameAttackSourceReading {
              source: "item",
              item: Some(GameInspectRelative {
                id: ObjectId::new(12, 0).expect("an id"),
                name: String::from("silencer"),
                is_online: true,
              }),
              entity: None,
              operation: ModifierOperation::Multiply,
              magnitude: 0.8,
            },
            GameAttackSourceReading {
              source: "timed_effects",
              item: None,
              entity: None,
              operation: ModifierOperation::Multiply,
              magnitude: 1.1,
            },
            GameAttackSourceReading {
              source: "round",
              item: None,
              entity: Some(String::from("ammo_ap")),
              operation: ModifierOperation::Multiply,
              magnitude: 1.1,
            },
          ],
        },
        GameAttackValueReading {
          name: "weapon_dispersion",
          unit: Some("deg"),
          base: 0.5,
          value: 2.0,
          sources: vec![GameAttackSourceReading {
            source: "holder",
            item: None,
            entity: None,
            operation: ModifierOperation::Add,
            magnitude: 1.500_000_1,
          }],
        },
        GameAttackValueReading {
          name: "range",
          unit: Some("m"),
          base: 100.0,
          value: 100.0,
          sources: Vec::new(),
        },
      ],
    }),
  };

  assert_eq!(
    report.describe(),
    [
      "wpn_ak74 (item 7) reload, aimed, suppressed",
      "motion reload at 0 rounds, 300 of 2500 ms",
      "rounds 27/30, carried 90, fire mode A",
      "ammo ammo_5_45x39_fmj",
      "launches vog at 32 m/s, raised for its drop while aimed",
      "dispersion 1.50 degrees",
      "sight x4.00 of x2.00 to x8.00 in 2 steps, scope (item 9)",
      "weapon_hit_power 0.484, from 0.500 by ×0.8 of 12 silencer, ×1.1 of timed effects, ×1.1 of ammo_ap",
      "weapon_dispersion 2.000 deg, from 0.500 by +1.5 of the holder",
      "range 100.000 m",
      "8 pellets, each with these values",
      "jams 1.2% of shots",
      "a shot wears it by 0.00120",
      "recoil 0.50 degrees up, -0.25 aside"
    ]
  );
}

#[test]
fn says_the_second_attack_that_the_firearm_is_in() {
  let mut hand: GameHandFrame = fixture_states::drawn_rifle();
  let describe = |hand: &GameHandFrame| -> String {
    GameWeaponReport {
      hand: hand.clone(),
      weapon: fixture_states::loaded_rifle(None),
      recoil: (0.0, 0.0),
      launch: None,
      throw: None,
      strike: None,
      second_strike: None,
      is_suppressed: false,
      sight_entity: None,
      attack: None,
    }
    .describe()
    .swap_remove(0)
  };

  hand.hand.attack = WeaponAttack::BuiltIn;
  assert_eq!(describe(&hand), "wpn_ak74 (item 7, second attack) showing");

  hand.hand.attack = WeaponAttack::Fitted(ObjectId::of_index(8));
  hand.config.attachment = Some(EntityName::new("launcher"));
  assert_eq!(
    describe(&hand),
    "wpn_ak74 (item 7, second attack of launcher, item 8) showing"
  );
}

#[test]
fn says_no_motion_or_ammo_and_leaves_out_a_fire_mode_that_no_definition_tells() {
  let report: GameWeaponReport = GameWeaponReport {
    hand: fixture_states::drawn_rifle(),
    weapon: GameWeaponModel {
      ammo: None,
      ..fixture_states::loaded_rifle(None)
    },
    recoil: (0.0, 0.0),
    launch: None,
    throw: None,
    strike: None,
    second_strike: None,
    is_suppressed: false,
    sight_entity: None,
    attack: None,
  };

  assert_eq!(
    report.describe(),
    [
      "wpn_ak74 (item 7) showing",
      "no motion",
      "rounds 27/30, carried 90",
      "ammo none",
      "dispersion 0.00 degrees"
    ]
  );
}

#[test]
fn says_how_a_thrown_weapon_is_thrown_and_the_throw_it_is_in() {
  let mut hand: GameHandFrame = fixture_states::drawn_rifle();
  let describe = |hand: &GameHandFrame| -> Vec<String> {
    GameWeaponReport {
      hand: hand.clone(),
      weapon: fixture_states::loaded_rifle(None),
      recoil: (0.0, 0.0),
      launch: None,
      throw: Some(WeaponThrow {
        speed: 25.0,
        charge: Some(WeaponThrowCharge {
          start_speed: 10.0,
          full_speed: 30.0,
          time: 1.0,
        }),
        is_unlimited: false,
      }),
      strike: None,
      second_strike: None,
      is_suppressed: false,
      sight_entity: None,
      attack: None,
    }
    .describe()
  };

  assert_eq!(
    describe(&hand)[2..4],
    ["carried 90", "throws at 25 m/s, held back at 10 to 30 m/s in 1 s"]
  );

  hand.hand.throw = Some(WeaponHandThrow {
    speed: 17.5,
    is_held: true,
    has_left: false,
  });
  assert_eq!(describe(&hand)[3], "readied to leave at 17.5 m/s, held back");

  hand.hand.throw = Some(WeaponHandThrow {
    speed: 17.5,
    is_held: false,
    has_left: true,
  });
  assert_eq!(describe(&hand)[3], "thrown at 17.5 m/s");
}

#[test]
fn says_how_a_weapon_strikes_and_how_its_second_attack_does() {
  let slash: WeaponStrike = WeaponStrike {
    hit: StrikeHit {
      damage_type: DefinitionReference::<DamageTypeKind>::parse("cut").expect("a name"),
      power: 1.0,
      impulse: 10.0,
      direction: Vec3::Z,
    },
    reach: StrikeReach {
      distance: 1.7,
      min_yaw: Some(-FRAC_PI_4),
      max_yaw: Some(FRAC_PI_4),
      min_pitch: None,
      max_pitch: None,
    },
    max_targets: 3,
    next_target_share: 0.75,
  };
  let mut stab: WeaponStrike = slash.clone();

  stab.hit.power = 3.0;
  stab.max_targets = 1;

  let report: GameWeaponReport = GameWeaponReport {
    hand: fixture_states::drawn_rifle(),
    weapon: fixture_states::loaded_rifle(None),
    recoil: (0.0, 0.0),
    launch: None,
    throw: None,
    strike: Some(slash),
    second_strike: Some(stab),
    is_suppressed: false,
    sight_entity: None,
    attack: None,
  };

  assert_eq!(
    report.describe()[2..4],
    [
      "strikes for 1 cut up to 1.70 m away, -45 to 45 degrees aside and -90 to 90 up, 3 at most, each ×0.75 of the last",
      "second attack strikes for 3 cut up to 1.70 m away, -45 to 45 degrees aside and -90 to 90 up, 1 at most",
    ]
  );
}
