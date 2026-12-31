//! First-person hands and weapon: placement, aiming, motions, lens, and the effects of shots.

use std::sync::Arc;
use std::time::{Duration, Instant};

use xrf_game_config::{ConfigFile, ConfigIssues};
use xrf_game_inventory::{AttachedModel, ItemAppearance};
use xrf_game_loop::{LoopFrame, LoopSnapshots};
use xrf_game_objects::{EntityName, ObjectId};
use xrf_game_state::fixtures::combat_fixtures::RIFLE_DEFINITIONS;
use xrf_game_state::fixtures::fixture_states;
use xrf_game_state::fixtures::weapon_definition_fixtures::read_weapon_definitions;
use xrf_game_state::{GameEquipmentModel, GameEquippedItemModel, GameFrame, GameHandFrame};
use xrf_game_weapons::{
  HandsMotion, HandsMotions, WeaponAction, WeaponConfigKey, WeaponConfigs, WeaponMotionPlay, WeaponState,
};
use xrf_math::glam::{Mat4, Vec3};
use xrf_renderer_contract::EngineSpace;
use xrf_world::{
  WorldHostAnchor, WorldHostAttachment, WorldHostCycle, WorldHostEffect, WorldHostGrassShot, WorldHostLight,
  WorldHostObject, WorldHostSocket, WorldHostTransform, WorldObjectKey, WorldObjectMobility, WorldObjectModel,
  WorldViewProvider,
};

use crate::hud::game_hud_part::GameHudPart;
use crate::hud::game_hud_visibility::GameHudVisibility;
use crate::view::game_camera_manager::GameCameraManager;
use crate::view::game_view_provider::GameViewProvider;
use crate::visual::game_hands::GameHands;
use crate::visual::game_player_hud::GamePlayerHud;

const RIFLE: &str = "hud = wpn_ak74_hud
hud_field_of_view = 41.5
aim.hands_time = 0.4
gun.muzzle.flame = weapons\\generic_weapon05
gun.muzzle.smoke = weapons\\generic_shoot_00
gun.muzzle.light.color = 0.6, 0.5, 0.3
gun.muzzle.light.range = 5
gun.muzzle.light.time = 0.2
gun.muzzle.light.color_spread = 0.05
gun.muzzle.light.range_spread = 0.5
gun.suppressed_muzzle.smoke = weapons\\generic_silencer
";

const HUD: &str = "
[weapon_hud.wpn_ak74_hud]
visual = weapons\\wpn_ak74_hud.ogf
fire_point.offset = 0, 0.042, 0.684
placement.hands.position = 0.1, -0.2, 0.3
placement.hands.orientation = 90, 0, 0
placement.item.position = 0, 0, 0.5
placement.anchor = 1
placement.aim_offset.position = 0, 0.1, 0
motions.idle.motion = hand_idle
motions.idle.item_motion = wpn_idle
motions.idle.speed = 2
";

pub(super) fn player_hud() -> GamePlayerHud {
  create_player_hud(HUD)
}

fn create_player_hud(hud: &str) -> GamePlayerHud {
  let motion: HandsMotion = HandsMotion {
    length: 2.0,
    speed: 1.0,
    is_stopped_at_end: false,
    marks: Vec::new(),
  };
  let system: ConfigFile = ConfigFile::parse("system.ltx", "[wpn_ak74]\n").expect("parsed");
  let mut rifle: String = RIFLE_DEFINITIONS.replace("hud = wpn_ak74_hud\n", RIFLE);

  if hud.contains("[weapon.launcher]") {
    rifle = rifle.replace("hud = wpn_ak74_hud\n", "hud = wpn_ak74_hud\nsecondary = launcher\n");
  }

  let weapons: WeaponConfigs = WeaponConfigs::read(
    &system,
    &read_weapon_definitions(&system, &format!("{rifle}{hud}")),
    "actor",
    &HandsMotions::new([(String::from("hand_idle"), motion)]),
    &mut ConfigIssues::default(),
  );

  GamePlayerHud::new(
    Arc::new(weapons),
    GameHands {
      visual: Some(Arc::from("hands\\wpn_hand")),
      anchors: vec![Arc::from("lead_gun"), Arc::from("l_hand")],
    },
  )
}

pub(super) fn drawn(started: u64, is_aiming: bool) -> GameFrame {
  let mut weapon: GameHandFrame = fixture_states::drawn_rifle();

  weapon.hand.is_aiming = is_aiming;
  weapon.hand.motion = Some(WeaponMotionPlay {
    action: WeaponAction::Idle,
    rounds: None,
    variant: 0,
    started,
    end: None,
    state: WeaponState::Idle,
    mark: None,
  });

  GameFrame {
    hand: Some(weapon),
    ..fixture_states::latest_frame(1).state
  }
}

#[test]
fn the_view_has_no_first_person_lens_while_the_weapon_is_hidden() {
  let at: Instant = Instant::now();
  let snapshots: Arc<LoopSnapshots<GameFrame>> = Arc::new(LoopSnapshots::default());
  let visibility: Arc<GameHudVisibility> = Arc::default();
  let provider: GameViewProvider = GameViewProvider::new(
    Arc::clone(&snapshots),
    Arc::new(GameCameraManager::default()),
    GameViewProvider::create_lens(),
  )
  .with_player_hud(Arc::new(player_hud()), Arc::clone(&visibility));

  snapshots.publish(
    at,
    LoopFrame {
      state: drawn(0, false),
      ..fixture_states::latest_frame(1)
    },
  );

  let has_lens = || provider.read(at).camera.first_person_field_of_view.is_some();

  assert!(has_lens());

  visibility.set_shown(&[GameHudPart::Indicators, GameHudPart::Crosshair], false);
  assert!(has_lens());

  visibility.set_shown(&[GameHudPart::Weapon], false);
  assert!(!has_lens());

  visibility.set_shown(&[GameHudPart::Weapon], true);
  assert!(has_lens());
}

#[test]
fn reads_the_hands_model_and_their_anchors_in_key_order() {
  let system: ConfigFile = ConfigFile::parse(
    "system.ltx",
    "[actor_hud_05]\nvisual = hands\\wpn_hand\nancor_1 = l_hand\nancor_0 = lead_gun\nscale = 1\n",
  )
  .expect("the config reads");

  assert_eq!(
    GameHands::of_system(&system),
    GameHands {
      visual: Some(Arc::from("hands\\wpn_hand")),
      anchors: vec![Arc::from("lead_gun"), Arc::from("l_hand")],
    }
  );
}

#[test]
fn reads_no_hands_where_their_section_is_missing() {
  let system: ConfigFile = ConfigFile::parse("system.ltx", "[actor]\n").expect("the config reads");

  assert_eq!(GameHands::of_system(&system), GameHands::default());
}

fn assert_near(actual: Mat4, expected: Mat4) {
  assert!(actual.abs_diff_eq(expected, 1e-5), "{actual:?} is not {expected:?}");
}

// A heading of a right angle turns the eye's `x` ahead, the view's `-z`, and its `z` to the right.
#[test]
fn stands_the_hands_before_the_eye_and_hangs_the_weapon_from_their_anchor() {
  let mut objects: Vec<WorldHostObject> = Vec::new();

  player_hud().append_objects(&drawn(0, false), &mut objects);

  assert_eq!(objects.len(), 2, "{objects:?}");
  assert_eq!(&*objects[0].model.visual, "hands\\wpn_hand");
  assert_eq!(objects[0].mobility, WorldObjectMobility::FirstPerson);
  assert_near(
    objects[0].transform,
    Mat4::from_cols(
      Vec3::NEG_Z.extend(0.0),
      Vec3::Y.extend(0.0),
      Vec3::X.extend(0.0),
      Vec3::new(0.1, -0.2, -0.3).extend(1.0),
    ),
  );
  assert_eq!(&*objects[1].model.visual, "weapons\\wpn_ak74_hud");
  assert_eq!(
    objects[1].attachment,
    Some(WorldHostAttachment {
      parent: objects[0].key,
      bone: Arc::from("l_hand"),
      is_root_locked: true,
    })
  );
  assert_near(objects[1].transform, Mat4::from_translation(Vec3::new(0.0, 0.0, -0.5)));

  // What hangs on the gun hangs on its first-person model.
  let mut fitted: GameFrame = drawn(0, false);
  let hand: &mut GameHandFrame = fitted.hand.as_mut().expect("a gun in hand");

  hand.appearance = Some(Arc::new(ItemAppearance {
    hidden_nodes: vec![Arc::from("wpn_launcher")],
    attachments: vec![AttachedModel {
      item: ObjectId::of_index(8),
      parent: hand.hand.item,
      socket: Arc::from("socket_scope"),
      visual: Arc::from("scope"),
      hidden_nodes: Vec::new(),
    }],
  }));
  objects.clear();
  player_hud().append_objects(&fitted, &mut objects);

  assert_eq!(&*objects[1].bone_visibility[0].bone, "wpn_launcher");
  assert_eq!(&*objects[2].model.visual, "scope");
  assert_eq!(objects[2].mobility, WorldObjectMobility::FirstPerson);
  assert_eq!(
    objects[2].attachment.as_ref().map(|attachment| attachment.parent),
    Some(objects[1].key)
  );

  objects.clear();
  player_hud().append_objects(&fixture_states::latest_frame(1).state, &mut objects);

  assert!(objects.is_empty(), "empty hands draw nothing");
}

// The models are the ones the drawn objects ask for, or keeping them would load others.
#[test]
fn keeps_the_models_of_the_hands_and_of_every_weapon_in_a_slot_loaded() {
  let hud: GamePlayerHud = player_hud();
  let mut fitted: GameFrame = drawn(0, false);
  let hand: &mut GameHandFrame = fitted.hand.as_mut().expect("a gun in hand");
  let appearance: Option<Arc<ItemAppearance>> = Some(Arc::new(ItemAppearance {
    hidden_nodes: Vec::new(),
    attachments: vec![AttachedModel {
      item: ObjectId::of_index(8),
      parent: hand.hand.item,
      socket: Arc::from("socket_scope"),
      visual: Arc::from("scope"),
      hidden_nodes: Vec::new(),
    }],
  }));

  hand.appearance.clone_from(&appearance);

  let equipment: GameEquipmentModel = GameEquipmentModel {
    items: vec![
      GameEquippedItemModel {
        entity: EntityName::new("detector_simple"),
        appearance: None,
      },
      GameEquippedItemModel {
        entity: hand.hand.entity.clone(),
        appearance,
      },
    ],
  };
  let mut objects: Vec<WorldHostObject> = Vec::new();
  let mut models: Vec<WorldObjectModel> = Vec::new();

  hud.append_objects(&fitted, &mut objects);
  hud.append_equipment_models(&equipment, &mut models);

  assert_eq!(models.len(), 3, "{models:?}");
  assert_eq!(
    models,
    objects
      .into_iter()
      .map(|object| object.model)
      .collect::<Vec<WorldObjectModel>>()
  );
}

#[test]
fn draws_the_weapon_by_the_hud_of_the_attack_it_is_in() {
  let hud: GamePlayerHud = create_player_hud(&format!(
    "{HUD}
[weapon_hud.launcher_hud]
visual = weapons\\wpn_ak74_launcher
motions.idle.motion = hand_idle

[weapon.launcher]
gun.ammo = ammo_5_45x39_fmj
gun.magazine_size = 1
hud = launcher_hud
gun.fire.rate = 60
gun.fire.modes = single
gun.bullet.speed = 1
gun.bullet.distance = 1
gun.bullet.hit_power = 0
gun.bullet.impulse = 0
gun.dispersion.base = 0
gun.recoil.relax_speed = 0
gun.recoil.dispersion = 0
gun.recoil.max_vertical = 0
gun.recoil.max_horizontal = 0
gun.recoil.step_horizontal = 0
gun.misfire.start_condition = 1
gun.misfire.end_probability = 0
gun.wear.first_shot = 0
"
  ));
  let mut frame: GameFrame = drawn(0, false);
  let find = |frame: &GameFrame| -> String { hud.find_drawn(frame).expect("drawn").2.visual.clone() };

  assert_eq!(find(&frame), "weapons\\wpn_ak74_hud");

  frame.hand.as_mut().expect("a gun in hand").config.is_secondary = true;

  assert_eq!(find(&frame), "weapons\\wpn_ak74_launcher");
  assert_eq!(hud.get_field_of_view(&frame), Some(41.5), "held as the weapon is");

  let mut models: Vec<WorldObjectModel> = Vec::new();

  hud.append_equipment_models(
    &GameEquipmentModel {
      items: vec![GameEquippedItemModel {
        entity: EntityName::new("wpn_ak74"),
        appearance: None,
      }],
    },
    &mut models,
  );
  assert_eq!(models.len(), 3, "the hands and the models of both attacks: {models:?}");
}

// The first frame moves nothing, and two fifths of `aim.hands_time` completes the move.
#[test]
fn eases_the_hands_toward_the_sights_while_aiming() {
  let hud: GamePlayerHud = player_hud();
  let frame: GameFrame = drawn(0, true);
  let start: Instant = Instant::now();
  let lift = |transforms: &[WorldHostTransform]| -> f32 { transforms[0].transform.w_axis.y + 0.2 };
  let mut transforms: Vec<WorldHostTransform> = Vec::new();

  hud.append_transforms(&frame, start, false, &mut transforms);
  hud.append_transforms(&frame, start + Duration::from_millis(80), false, &mut transforms);
  hud.append_transforms(&frame, start + Duration::from_millis(500), true, &mut transforms);
  hud.append_transforms(&frame, start + Duration::from_millis(1000), false, &mut transforms);

  let lifts: Vec<f32> = transforms.chunks(1).map(lift).collect();

  assert!(lifts[0].abs() < 1e-6, "{lifts:?}");
  assert!((lifts[1] - 0.05).abs() < 1e-5, "half way: {lifts:?}");
  assert!((lifts[2] - 0.05).abs() < 1e-5, "held while paused: {lifts:?}");
  assert!((lifts[3] - 0.1).abs() < 1e-5, "at the sights: {lifts:?}");
}

// Unturned, the hands' `x` points ahead and their `y` up.
#[test]
fn a_turn_to_the_sights_goes_right_down_and_anticlockwise() {
  let aim = |rotation: &str| -> Mat4 {
    let hud: GamePlayerHud = create_player_hud(&HUD.replace(
      "placement.aim_offset.position = 0, 0.1, 0",
      &format!("placement.aim_offset.rotation = {rotation}"),
    ));
    let start: Instant = Instant::now();
    let mut transforms: Vec<WorldHostTransform> = Vec::new();

    hud.append_transforms(&drawn(0, true), start, false, &mut transforms);
    hud.append_transforms(&drawn(0, true), start + Duration::from_secs(1), false, &mut transforms);

    transforms[1].transform
  };

  assert!(aim("0, 1.5707964, 0").x_axis.abs_diff_eq(Vec3::X.extend(0.0), 1e-5));
  assert!(aim("1.5707964, 0, 0").x_axis.abs_diff_eq(Vec3::NEG_Y.extend(0.0), 1e-5));
  assert!(aim("0, 0, 1.5707964").y_axis.abs_diff_eq(Vec3::NEG_X.extend(0.0), 1e-5));
}

#[test]
fn plays_the_weapon_state_s_motion_on_the_hands_and_the_weapon() {
  let hud: GamePlayerHud = player_hud();
  let mut cycles: Vec<WorldHostCycle> = Vec::new();

  hud.append_cycles(&drawn(5_000, false), false, &mut cycles);
  hud.append_cycles(&drawn(5_000, false), true, &mut cycles);

  assert_eq!(
    cycles
      .iter()
      .map(|cycle| (&*cycle.motion, cycle.fallback.as_deref(), cycle.rate, cycle.play))
      .collect::<Vec<(&str, Option<&str>, f32, u64)>>(),
    [
      ("hand_idle", None, 2.0, 5_000),
      ("wpn_idle", Some("idle"), 2.0, 5_000),
      ("hand_idle", None, 0.0, 5_000),
      ("wpn_idle", Some("idle"), 0.0, 5_000)
    ]
  );
  assert_ne!(cycles[0].key, cycles[1].key);
  assert_eq!(cycles[0].key, WorldObjectKey::new(u64::MAX - 1));
  assert!((hud.get_field_of_view(&drawn(0, false)).expect("drawn") - 41.5).abs() < 1e-4);
  assert_eq!(hud.get_field_of_view(&fixture_states::latest_frame(1).state), None);
}

#[test]
fn flames_smokes_and_flashes_each_shot_at_the_fire_point() {
  let hud: GamePlayerHud = player_hud();
  let start: Duration = Duration::from_secs(3);
  let frame: GameFrame = drawn(0, false);
  let mut effects: Vec<WorldHostEffect> = Vec::new();
  let mut lights: Vec<WorldHostLight> = Vec::new();
  let anchor: WorldHostAnchor = WorldHostAnchor::Socket(WorldHostSocket {
    object: WorldObjectKey::new(u64::MAX),
    bone: Arc::from("wpn_body"),
    offset: Vec3::new(0.0, 0.042, -0.684),
  });

  hud.append_lights(&frame, start, &mut lights);
  assert!(lights.is_empty(), "no flash before a shot");

  hud.shoot(&WeaponConfigKey::new(EntityName::new("wpn_ak74")), 7, false, start);
  hud.take_effects(&mut effects);
  hud.take_effects(&mut effects);

  assert_eq!(
    effects,
    [
      WorldHostEffect {
        anchor: anchor.clone(),
        particles: Arc::from("weapons\\generic_weapon05"),
        is_following: true,
      },
      WorldHostEffect {
        anchor: anchor.clone(),
        particles: Arc::from("weapons\\generic_shoot_00"),
        is_following: false,
      },
    ]
  );

  hud.append_lights(&frame, start, &mut lights);
  hud.append_lights(&frame, start + Duration::from_millis(100), &mut lights);
  hud.append_lights(&frame, start + Duration::from_millis(200), &mut lights);
  hud.append_lights(&fixture_states::latest_frame(1).state, start, &mut lights);

  assert_eq!(lights.len(), 2, "faded at its time, none undrawn: {lights:?}");
  assert_eq!(lights[0].anchor, anchor);

  let base: Vec3 = Vec3::new(0.6, 0.5, 0.3);

  assert!(
    (lights[0].color - base).abs().max_element() <= 0.05 + 1e-6,
    "{lights:?}"
  );
  assert!((lights[0].range - 5.0).abs() <= 0.5 + 1e-6, "{lights:?}");
  assert!(
    (lights[1].color - lights[0].color * 0.5).abs().max_element() < 1e-4,
    "{lights:?}"
  );
  assert!((lights[1].range - lights[0].range * 0.5).abs() < 1e-4, "{lights:?}");
}

#[test]
fn a_suppressed_shot_has_the_muzzle_effects_of_its_own() {
  let hud: GamePlayerHud = player_hud();
  let mut effects: Vec<WorldHostEffect> = Vec::new();
  let mut lights: Vec<WorldHostLight> = Vec::new();

  hud.shoot(
    &WeaponConfigKey::new(EntityName::new("wpn_ak74")),
    7,
    true,
    Duration::ZERO,
  );
  hud.take_effects(&mut effects);
  hud.append_lights(&drawn(0, false), Duration::ZERO, &mut lights);

  assert_eq!(
    effects.iter().map(|effect| &*effect.particles).collect::<Vec<&str>>(),
    ["weapons\\generic_silencer"]
  );
  assert!(lights.is_empty(), "it gives no flash: {lights:?}");
}

#[test]
fn pushes_the_grass_ahead_of_the_eye_once_a_shot() {
  let hud: GamePlayerHud = player_hud();
  let frame: GameFrame = drawn(0, false);
  let mut shots: Vec<WorldHostGrassShot> = Vec::new();

  hud.shoot(
    &WeaponConfigKey::new(EntityName::new("wpn_ak74")),
    7,
    false,
    Duration::ZERO,
  );
  hud.shoot(
    &WeaponConfigKey::new(EntityName::new("wpn_unknown")),
    9,
    false,
    Duration::ZERO,
  );
  hud.take_grass_shots(&frame, &mut shots);
  hud.take_grass_shots(&frame, &mut shots);

  let direction: Vec3 = frame.camera.get_forward().normalize();
  let ahead: Vec3 = EngineSpace::mirror(frame.camera.position + direction * 1.5);

  assert_eq!(shots.iter().map(|shot| shot.key).collect::<Vec<u64>>(), [7, 9]);
  assert!((shots[0].position - ahead).length() < 1e-5, "{shots:?}");
  assert!(
    (shots[0].direction - EngineSpace::mirror(direction)).length() < 1e-5,
    "{shots:?}"
  );
}

#[test]
fn forgets_the_shots_no_level_took() {
  let hud: GamePlayerHud = player_hud();
  let frame: GameFrame = drawn(0, false);
  let mut effects: Vec<WorldHostEffect> = Vec::new();
  let mut shots: Vec<WorldHostGrassShot> = Vec::new();
  let mut lights: Vec<WorldHostLight> = Vec::new();

  hud.shoot(
    &WeaponConfigKey::new(EntityName::new("wpn_ak74")),
    7,
    false,
    Duration::ZERO,
  );
  hud.forget_shots();
  hud.take_effects(&mut effects);
  hud.take_grass_shots(&frame, &mut shots);
  hud.append_lights(&frame, Duration::ZERO, &mut lights);

  assert!(effects.is_empty() && shots.is_empty() && lights.is_empty());
}
