//! Checks whom a bullet may miss by its weapon's chance, and from what distance.

use xrf_game_contract::Shot;
use xrf_game_objects::{EntityName, ObjectId};
use xrf_game_serialization::{StateEncoder, StateKeys, StateReadMode, StateReadNote, StateReader, StateSerialize};
use xrf_math::glam::Vec3;

use crate::config::ballistics_config::BallisticsConfig;
use crate::flight::bullet::Bullet;
use crate::tests::fixtures::{Level, PLANK, STONE, Scene, SphereBody, shot};

const SHOOTER: u32 = 1;
const TARGET: u32 = 5;

fn id(index: u32) -> ObjectId {
  ObjectId::new(index, 0).expect("an id")
}

fn chancy(hit_probability: f32) -> Shot {
  Shot {
    hit_probability,
    ..shot(Vec3::X)
  }
}

/// Returns the body of each surface hit, `None` for the wall 40 m away.
fn fly(shot: Shot, places: &[f32], material: u16, player: Option<u32>) -> Vec<Option<u32>> {
  let mut scene: Scene = Scene::new(Level::default().with_ground().with_wall(40.0, STONE).build());

  for x in places {
    scene.stand(SphereBody {
      object: id(TARGET),
      center: Vec3::new(*x, 1.0, 0.0),
      radius: 0.3,
      material,
    });
  }

  scene.player = player.map(id);
  scene.fire(shot).run(5);

  scene
    .hits
    .iter()
    .map(|hit| hit.target.map(|target| target.object.get_index()))
    .collect()
}

#[test]
fn a_bullet_of_no_chance_flies_through_the_player_to_the_wall() {
  let mut scene: Scene = Scene::new(Level::default().with_wall(10.0, STONE).build());

  scene.fire(chancy(0.0)).run(1);

  let alone: Vec3 = scene.hits[0].point;

  assert_eq!(fly(chancy(0.0), &[5.0, 6.0], STONE, Some(TARGET)), [None]);

  scene = Scene::new(Level::default().with_wall(10.0, STONE).build());
  scene.stand(SphereBody {
    object: id(TARGET),
    center: Vec3::new(5.0, 1.0, 0.0),
    radius: 0.3,
    material: STONE,
  });
  scene.player = Some(id(TARGET));
  scene.fire(chancy(0.0)).run(1);

  assert_eq!(scene.hits[0].point, alone);
}

// The chance is 1 at the muzzle and the weapon's own from 3 m on.
#[test]
fn a_bullets_chance_falls_from_certain_to_its_weapons_over_the_distance() {
  let config: BallisticsConfig = BallisticsConfig::default();
  let mut bullet: Bullet = Bullet::fire(&chancy(0.4), Vec3::X);

  assert_eq!(bullet.get_hit_chance(&config, 0.0), 1.0);
  assert!((bullet.get_hit_chance(&config, 1.5) - 0.7).abs() < 1e-6);
  assert!((bullet.get_hit_chance(&config, 30.0) - 0.4).abs() < 1e-6);

  bullet.distance = 1.5;

  assert!(
    (bullet.get_hit_chance(&config, 1.5) - 0.4).abs() < 1e-6,
    "what it flew counts"
  );
  assert_eq!(fly(chancy(0.0), &[0.3005], STONE, Some(TARGET)), [Some(TARGET)]);
}

#[test]
fn a_share_of_the_bullets_hits_the_player() {
  let mut scene: Scene = Scene::new(Level::default().with_wall(10.0, STONE).build());

  scene.stand(SphereBody {
    object: id(TARGET),
    center: Vec3::new(5.0, 1.0, 0.0),
    radius: 0.3,
    material: STONE,
  });
  scene.player = Some(id(TARGET));

  for _ in 0..400 {
    scene.fire(chancy(0.25)).run(1);
  }

  let hits: usize = scene.hits.iter().filter(|hit| hit.target.is_some()).count();

  assert_eq!(scene.hits.len(), 400, "each round strikes the player or the wall");
  assert!((70..=130).contains(&hits), "{hits}");
}

#[test]
fn only_the_living_player_is_missed_and_only_by_anothers_bullet() {
  assert_eq!(fly(chancy(0.0), &[5.0], STONE, None), [Some(TARGET)]);
  assert_eq!(fly(chancy(0.0), &[5.0], STONE, Some(SHOOTER)), [Some(TARGET)]);

  let own: Shot = Shot {
    shooter: id(TARGET),
    ..chancy(0.0)
  };

  // Far enough that a round can hit its shooter.
  assert_eq!(fly(own, &[30.0], STONE, Some(TARGET)), [Some(TARGET)]);
}

// A certain hit draws nothing, so the round pierces the player and a creature with the same bend.
#[test]
fn a_certain_hit_draws_nothing() {
  let run = |player: Option<ObjectId>| {
    let mut scene: Scene = Scene::new(Level::default().with_wall(10.0, STONE).build());

    scene.stand(SphereBody {
      object: id(TARGET),
      center: Vec3::new(5.0, 1.0, 0.0),
      radius: 0.3,
      material: PLANK,
    });
    scene.player = player;
    scene.fire(chancy(1.0)).run(1);
    scene.hits
  };

  assert_eq!(run(Some(id(TARGET))), run(None));
}

#[test]
fn a_save_keeps_a_bullets_chance_and_one_without_it_hits_for_certain() {
  #[derive(StateSerialize)]
  struct Older {
    #[state(required)]
    weapon: ObjectId,
    #[state(required)]
    owner: ObjectId,
    #[state(required)]
    ammo: EntityName,
  }

  let encode = |write: &dyn Fn(&mut StateEncoder<'_>)| -> Vec<u8> {
    let keys: StateKeys<'_> = StateKeys::default();
    let mut encoder: StateEncoder<'_> = StateEncoder::new(&keys);

    write(&mut encoder);
    encoder.finish().expect("a save")
  };
  let decode = |body: &[u8], mode: StateReadMode| -> (Bullet, Vec<StateReadNote>) {
    let keys: StateKeys<'_> = StateKeys::default();
    let mut reader: StateReader<'_> = StateReader::new(body, mode, &keys).expect("a name table");
    let bullet: Bullet = reader.read_whole().expect("a bullet");

    (bullet, reader.get_notes().to_vec())
  };
  let bullet: Bullet = Bullet::fire(&chancy(0.4), Vec3::X);
  let saved: Vec<u8> = encode(&|encoder| bullet.write(encoder));

  assert_eq!(decode(&saved, StateReadMode::Strict).0, bullet);

  let older: Older = Older {
    weapon: bullet.weapon,
    owner: bullet.owner,
    ammo: bullet.ammo,
  };
  let saved: Vec<u8> = encode(&|encoder| older.write(encoder));
  let (read, notes): (Bullet, Vec<StateReadNote>) = decode(&saved, StateReadMode::Tolerant);

  assert_eq!(read.hit_probability, 1.0);
  assert!(
    notes.contains(&StateReadNote::Defaulted {
      owner: "Bullet",
      field: String::from("hit_probability"),
    }),
    "{notes:?}"
  );
}
