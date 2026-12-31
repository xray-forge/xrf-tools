use xrf_game_attributes::{
  AttributeAggregate, AttributeId, AttributeModifier, CreatureAttributes, ModifierOperation, SourcedModifier,
};
use xrf_game_contract::fixtures::sound_fixtures::sound;
use xrf_game_contract::{Shot, ViewState, WeaponCommand};
use xrf_game_objects::ObjectId;

use crate::attribute::weapon_attribute::WeaponAttribute;
use crate::definition::weapon_player_sounds::WeaponPlayerSounds;
use crate::definition::weapon_sounds::WeaponSounds;
use crate::event::weapon_event_kind::WeaponEventKind;
use crate::tests::fixtures::{GROZA, PUMP, RIFLE, SUPPRESSOR, UNDERBARREL};
use crate::tests::scene::Scene;

fn drawn_rifle() -> (Scene, ObjectId) {
  let mut scene: Scene = Scene::new();
  let rifle: ObjectId = scene.give(RIFLE);

  scene.load(rifle, 30, 0);
  scene.activate(scene.player, rifle);
  scene.run(0.6);
  scene.command(WeaponCommand::FireMode { is_next: true });
  scene.run(0.01);
  scene.take_sounds();

  (scene, rifle)
}

fn fire_once(scene: &mut Scene) -> Shot {
  scene.command(WeaponCommand::Fire { is_down: true });
  scene.command(WeaponCommand::Fire { is_down: false });
  scene.run(0.2);

  let shots: Vec<Shot> = scene.take_shots();

  assert_eq!(shots.len(), 1);

  shots[0].clone()
}

fn find(scene: &Scene, attribute: WeaponAttribute) -> AttributeId {
  scene.attributes.find(attribute.get_name()).expect("declared")
}

/// Has `source` modify `attribute` of what `wearer` is or holds.
fn wear(
  scene: &mut Scene,
  wearer: ObjectId,
  source: ObjectId,
  attribute: WeaponAttribute,
  operation: ModifierOperation,
  magnitude: f32,
) {
  let modifier: SourcedModifier = SourcedModifier {
    source,
    modifier: AttributeModifier {
      attribute: find(scene, attribute),
      operation,
      magnitude,
    },
  };

  scene.inventory.worn.entry(wearer).or_default().push(modifier);
}

#[test]
fn what_is_fitted_modifies_each_attribute_of_the_shot_until_it_is_removed() {
  let (mut scene, rifle) = drawn_rifle();
  let bare: Shot = fire_once(&mut scene);
  let bare_kick: f32 = scene.take_kicks().iter().map(|kick: &ViewState| kick.pitch).sum();
  let suppressor: ObjectId = scene.fit(rifle, SUPPRESSOR);

  for (attribute, factor) in [
    (WeaponAttribute::HitPower, 0.8),
    (WeaponAttribute::Impulse, 0.7),
    (WeaponAttribute::BulletSpeed, 0.5),
    (WeaponAttribute::Dispersion, 2.0),
    (WeaponAttribute::Recoil, 0.0),
  ] {
    wear(
      &mut scene,
      rifle,
      suppressor,
      attribute,
      ModifierOperation::Multiply,
      factor,
    );
  }

  let fitted: Shot = fire_once(&mut scene);

  assert_eq!(fitted.power, bare.power * 0.8);
  assert_eq!(fitted.impulse, bare.impulse * 0.7);
  assert_eq!(fitted.speed, bare.speed * 0.5);
  assert!(
    (fitted.dispersion - bare.dispersion - 0.5_f32.to_radians()).abs() < 1e-3,
    "the weapon's own half a degree is doubled, and the holder's share stays: {} and {}",
    bare.dispersion,
    fitted.dispersion
  );
  assert_ne!(bare_kick, 0.0);
  assert_eq!(scene.take_kicks(), [], "no recoil is left");

  scene.inventory.worn.clear();

  assert_eq!(fire_once(&mut scene).power, bare.power);
}

#[test]
fn what_is_fitted_to_the_weapon_leaves_its_second_attack_alone() {
  for (entity, attachment) in [(RIFLE, Some(UNDERBARREL)), (GROZA, None)] {
    let mut scene: Scene = Scene::new();
    let rifle: ObjectId = scene.give(entity);

    if let Some(attachment) = attachment {
      scene.fit(rifle, attachment);
    }

    scene.activate(scene.player, rifle);
    scene.run(5.0);

    let own: f32 = scene.get_player().dispersion.current;

    scene.command(WeaponCommand::SwitchAttack);
    scene.run(5.0);

    let second: f32 = scene.get_player().dispersion.current;
    let suppressor: ObjectId = scene.fit(rifle, SUPPRESSOR);

    wear(
      &mut scene,
      rifle,
      suppressor,
      WeaponAttribute::Dispersion,
      ModifierOperation::Multiply,
      2.0,
    );
    scene.run(5.0);
    assert!(
      (scene.get_player().dispersion.current - second).abs() < 1e-4,
      "{entity}"
    );

    scene.command(WeaponCommand::SwitchAttack);
    scene.run(5.0);
    assert!(scene.get_player().dispersion.current > own + 1e-3, "{entity}");
  }
}

#[test]
fn what_the_holder_wears_and_its_effects_join_what_is_fitted() {
  let (mut scene, rifle) = drawn_rifle();
  let bare: Shot = fire_once(&mut scene);
  let player: ObjectId = scene.player;
  let mut row: CreatureAttributes = CreatureAttributes::default();
  let mut timed: AttributeAggregate = AttributeAggregate::new(find(&scene, WeaponAttribute::HitPower));

  timed.multiply = 2.0;
  row.set_aggregates(vec![timed]);
  scene.attribute_rows.insert(player, row, 0);
  wear(
    &mut scene,
    rifle,
    rifle,
    WeaponAttribute::HitPower,
    ModifierOperation::Add,
    0.4,
  );
  wear(
    &mut scene,
    player,
    player,
    WeaponAttribute::HitPower,
    ModifierOperation::Multiply,
    0.5,
  );
  wear(
    &mut scene,
    player,
    player,
    WeaponAttribute::Dispersion,
    ModifierOperation::Add,
    1.0,
  );

  let shot: Shot = fire_once(&mut scene);

  assert!((shot.power - 1.0).abs() < 1e-6, "0.6 and 0.4, halved and doubled");
  assert!(
    (shot.dispersion - bare.dispersion - 1.0_f32.to_radians()).abs() < 1e-3,
    "an added angle is in degrees"
  );
}

#[test]
fn what_is_fitted_counts_once_where_the_holder_wears_the_weapon_too() {
  let (mut scene, rifle) = drawn_rifle();
  let bare: Shot = fire_once(&mut scene);
  let player: ObjectId = scene.player;
  let suppressor: ObjectId = scene.fit(rifle, SUPPRESSOR);

  for wearer in [rifle, player] {
    wear(
      &mut scene,
      wearer,
      suppressor,
      WeaponAttribute::HitPower,
      ModifierOperation::Multiply,
      0.5,
    );
  }

  assert_eq!(fire_once(&mut scene).power, bare.power * 0.5);
}

#[test]
fn what_is_fitted_in_another_gun_that_the_holder_wears_leaves_the_gun_in_hand_alone() {
  let (mut scene, _) = drawn_rifle();
  let bare: Shot = fire_once(&mut scene);
  let player: ObjectId = scene.player;
  let slung: ObjectId = scene.give(PUMP);
  let suppressor: ObjectId = scene.fit(slung, SUPPRESSOR);

  wear(
    &mut scene,
    player,
    suppressor,
    WeaponAttribute::HitPower,
    ModifierOperation::Multiply,
    0.5,
  );

  assert_eq!(fire_once(&mut scene).power, bare.power);
}

// Aimed, the rifle climbs 0.25 degrees a shot and 0.1 more for each earlier shot of the pull.
#[test]
fn an_aimed_pull_climbs_by_the_modified_recoil_which_may_turn_the_view_down() {
  let (mut scene, rifle) = drawn_rifle();
  let grip: ObjectId = scene.fit(rifle, "grip");

  scene.command(WeaponCommand::FireMode { is_next: true });
  scene.command(WeaponCommand::FireMode { is_next: true });
  scene.command(WeaponCommand::Aim { is_down: true });
  scene.run(0.6);
  wear(
    &mut scene,
    rifle,
    grip,
    WeaponAttribute::Recoil,
    ModifierOperation::Add,
    0.05,
  );
  wear(
    &mut scene,
    rifle,
    grip,
    WeaponAttribute::RecoilIncrement,
    ModifierOperation::Multiply,
    -2.0,
  );
  scene.take_kicks();
  scene.command(WeaponCommand::Fire { is_down: true });
  scene.run(0.25);

  let pitches: Vec<f32> = scene
    .take_kicks()
    .iter()
    .map(|kick: &ViewState| kick.pitch.to_degrees())
    .collect();

  assert_eq!(pitches.len(), 3, "{pitches:?}");

  for (pitch, expected) in pitches.iter().zip([-0.3, -0.1, 0.1]) {
    assert!((pitch - expected).abs() < 1e-4, "{pitches:?}");
  }
}

#[test]
fn the_crosshair_opens_by_the_modified_dispersion() {
  let (mut scene, rifle) = drawn_rifle();
  let bare: f32 = scene.get_player().dispersion.current;
  let suppressor: ObjectId = scene.fit(rifle, SUPPRESSOR);

  wear(
    &mut scene,
    rifle,
    suppressor,
    WeaponAttribute::Dispersion,
    ModifierOperation::Multiply,
    2.0,
  );
  scene.run(0.2);

  assert!((scene.get_player().dispersion.current - bare - 0.5_f32.to_radians()).abs() < 1e-5);
}

#[test]
fn an_attachment_that_suppresses_changes_the_sound_and_the_event_of_a_shot() {
  let (mut scene, rifle) = drawn_rifle();

  fire_once(&mut scene);
  assert!(!scene.is_last_shot_suppressed());
  assert_eq!(scene.take_sounds()[0], "ak74_first");

  let suppressor: ObjectId = scene.fit(rifle, SUPPRESSOR);

  fire_once(&mut scene);
  assert!(scene.is_last_shot_suppressed());
  assert_eq!(scene.take_sounds(), ["ak74_suppressed"]);

  scene.objects.transfer(suppressor, None, 0);
  scene.fit(rifle, "wpn_addon_scope");
  fire_once(&mut scene);
  assert_eq!(
    scene.take_sounds()[0],
    "ak74_first",
    "another attachment suppresses nothing"
  );
}

#[test]
fn a_suppressed_shot_without_a_sound_of_its_own_plays_as_any_other() {
  let shot = |is_suppressed: bool| WeaponEventKind::Shot {
    is_first: false,
    is_misfired: false,
    is_suppressed,
    rounds: 1,
  };
  let play = |sounds: &WeaponSounds, is_suppressed: bool, is_player: bool| {
    sounds
      .find_played(shot(is_suppressed), is_player)
      .map(|sound| String::from(sound.get_name()))
      .unwrap_or_default()
  };
  let mut sounds: WeaponSounds = WeaponSounds {
    shot: sound("shot"),
    suppressed_shot: sound("suppressed"),
    player: WeaponPlayerSounds {
      shot: sound("player shot"),
      suppressed_shot: sound("player suppressed"),
      ..WeaponPlayerSounds::default()
    },
    ..WeaponSounds::default()
  };

  assert_eq!(play(&sounds, true, true), "player suppressed");
  assert_eq!(play(&sounds, true, false), "suppressed");
  assert_eq!(play(&sounds, false, true), "player shot");
  sounds.player.suppressed_shot = None;
  assert_eq!(
    play(&sounds, true, true),
    "suppressed",
    "before the player's ordinary shot"
  );
  sounds.suppressed_shot = None;
  assert_eq!(play(&sounds, true, true), "player shot");
}
