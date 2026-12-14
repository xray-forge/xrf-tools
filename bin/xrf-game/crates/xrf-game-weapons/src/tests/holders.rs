use xrf_game_contract::Shot;
use xrf_game_inventory::InventoryConfig;
use xrf_game_objects::ObjectId;
use xrf_spawn::ClsId;

use crate::config::weapon_difficulty::WeaponDifficulty;
use crate::state::weapon_command::WeaponCommand;
use crate::tests::fixtures::RIFLE;
use crate::tests::scene::Scene;

/// A scene with two stalkers hitting at the master's power, each holding a drawn rifle of 5 rounds, turned to its
/// single-shot mode.
fn armed_pair() -> (Scene, [ObjectId; 2]) {
  let mut scene: Scene = Scene::new();
  let holders: [ObjectId; 2] = [0, 1].map(|_| scene.add_holder(("stalker", ClsId::AiStlS), WeaponDifficulty::Master));

  for holder in holders {
    let rifle: ObjectId = scene.give_to(holder, RIFLE);

    scene.load(rifle, (5, 0));
    // A stalker takes nothing in hand on its own.
    scene
      .inventory
      .edit(0)
      .activate(&scene.objects, holder, InventoryConfig::RIFLE_SLOT)
      .expect("activated");
  }

  scene.run(0.6);

  for holder in holders {
    scene.command_holder(holder, WeaponCommand::FireMode { is_next: true });
  }

  scene.run(0.01);
  scene.take_shots();

  (scene, holders)
}

/// Pulls the trigger of each of `pulling` in that order within one tick, and answers the shots the pulls fired.
fn pull(scene: &mut Scene, pulling: &[ObjectId]) -> Vec<Shot> {
  for holder in pulling {
    scene.command_holder(*holder, WeaponCommand::Fire { is_down: true });
    scene.command_holder(*holder, WeaponCommand::Fire { is_down: false });
  }

  scene.run(0.2);

  scene.take_shots()
}

/// The shot `holder` fired among `shots`.
fn find_shot(shots: &[Shot], holder: ObjectId) -> Shot {
  shots
    .iter()
    .find(|shot| shot.shooter == holder)
    .cloned()
    .expect("a shot of the holder")
}

#[test]
fn a_holder_other_than_the_player_fires_from_its_own_aim_at_its_own_power() {
  let (mut scene, [first, _]) = armed_pair();
  let shots: Vec<Shot> = pull(&mut scene, &[first]);

  assert_eq!(shots.len(), 1);
  assert_eq!(shots[0].shooter, first);
  assert!((shots[0].power - 0.6).abs() < 1e-6, "the rifle's master power");
  assert!(
    scene.take_kicks().is_empty(),
    "a holder with no view of its own kicks no view"
  );
}

#[test]
fn two_holders_firing_in_one_tick_fire_as_each_would_alone() {
  let (_, [first, second]) = armed_pair();
  let [first_alone, second_alone, both, both_reversed]: [Vec<Shot>; 4] =
    [vec![first], vec![second], vec![first, second], vec![second, first]]
      .map(|pulling| pull(&mut armed_pair().0, &pulling));

  assert_eq!(both.len(), 2);
  assert_eq!(
    both, both_reversed,
    "the order the holders were asked in changes nothing"
  );
  assert_eq!(find_shot(&both, first), find_shot(&first_alone, first));
  assert_eq!(
    find_shot(&both, second),
    find_shot(&second_alone, second),
    "each holder fires as it would alone, whoever else fires"
  );
}
