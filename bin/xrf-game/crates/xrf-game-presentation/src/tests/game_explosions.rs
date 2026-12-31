//! Explosions as the world shows them: their particles once and their light while it fades.

use std::sync::Arc;
use std::time::Duration;

use xrf_definition::{DefinitionLayer, DefinitionSource};
use xrf_game_ballistics::{Explosion, ExplosionDefinition, ExplosionDefinitions};
use xrf_game_contract::fixtures::damage_type_fixtures::damage_type_names;
use xrf_game_contract::fixtures::reference_fixtures::refer_to_all;
use xrf_game_definition::{DefinitionKinds, DefinitionLoader};
use xrf_game_objects::{EntityName, ObjectId};
use xrf_math::glam::Vec3;
use xrf_renderer_contract::EngineSpace;
use xrf_world::{WorldHostAnchor, WorldHostEffect, WorldHostLight};

use crate::visual::game_explosions::GameExplosions;

const EXPLOSIONS: &str = "\
[explosion.grenade]
particles = fireball
light.color = 2, 1, 0.5
light.range = 14
light.time = 0.8
blast.radius = 6
blast.power = 3
blast.damage_type = explosion

[explosion.charge]
blast.radius = 6
blast.power = 3
blast.damage_type = explosion
";

fn explosions() -> GameExplosions {
  let mut loader: DefinitionLoader = DefinitionLoader::new(
    DefinitionKinds::default().with::<ExplosionDefinition>(),
    &[DefinitionLayer {
      files: vec![DefinitionSource {
        path: String::from("explosions.ltx"),
        bytes: EXPLOSIONS.as_bytes().to_vec(),
      }],
    }],
  )
  .with_others(damage_type_names());
  let definitions: ExplosionDefinitions = ExplosionDefinitions::read(&mut loader, &refer_to_all(EXPLOSIONS));

  assert!(loader.finish().is_empty());

  GameExplosions::new(Arc::new(definitions))
}

fn explosion(entity: &str, x: f32) -> Explosion {
  Explosion {
    entity: EntityName::new(entity),
    position: Vec3::new(x, 0.0, 3.0),
    owner: ObjectId::of_index(0),
  }
}

fn take_effects(explosions: &GameExplosions) -> Vec<WorldHostEffect> {
  let mut effects: Vec<WorldHostEffect> = Vec::new();

  explosions.take_effects(&mut effects);

  effects
}

fn read_lights(explosions: &GameExplosions, milliseconds: u64) -> Vec<WorldHostLight> {
  let mut lights: Vec<WorldHostLight> = Vec::new();

  explosions.append_lights(Duration::from_millis(milliseconds), &mut lights);

  lights
}

#[test]
fn starts_the_particles_of_an_explosion_once_where_it_went_off() {
  let explosions: GameExplosions = explosions();
  let grenade: Explosion = explosion("grenade", 5.0);

  explosions.show(&grenade, Duration::ZERO);
  explosions.show(&explosion("charge", 1.0), Duration::ZERO);
  explosions.show(&explosion("bolt", 1.0), Duration::ZERO);

  assert_eq!(
    take_effects(&explosions),
    [WorldHostEffect {
      anchor: WorldHostAnchor::Position(EngineSpace::mirror(grenade.get_source())),
      particles: Arc::from("fireball"),
      is_following: false,
    }],
    "neither one without particles nor what does not explode starts any"
  );
  assert!(take_effects(&explosions).is_empty());
}

#[test]
fn fades_the_light_of_each_explosion_by_its_own_time_and_keeps_its_range_and_key() {
  let explosions: GameExplosions = explosions();

  explosions.show(&explosion("grenade", 5.0), Duration::ZERO);
  explosions.show(&explosion("grenade", 9.0), Duration::from_millis(400));

  let lights: Vec<WorldHostLight> = read_lights(&explosions, 400);

  assert_eq!(lights.len(), 2);
  assert!(
    lights[0].color.abs_diff_eq(Vec3::new(1.0, 0.5, 0.25), 1e-5),
    "{lights:?}"
  );
  assert!(
    lights[1].color.abs_diff_eq(Vec3::new(2.0, 1.0, 0.5), 1e-5),
    "{lights:?}"
  );
  assert!(lights.iter().all(|light| light.range == 14.0 && light.is_shadowed));
  assert!(lights[0].key != lights[1].key && lights.iter().all(|light| light.key != 0));

  let left: Vec<WorldHostLight> = read_lights(&explosions, 800);

  assert_eq!(
    left.iter().map(|light| light.key).collect::<Vec<u64>>(),
    [lights[1].key]
  );
  assert!(read_lights(&explosions, 1200).is_empty());
}

#[test]
fn forgets_the_explosions_of_a_level_left() {
  let explosions: GameExplosions = explosions();

  explosions.show(&explosion("grenade", 5.0), Duration::ZERO);
  explosions.forget();

  assert!(take_effects(&explosions).is_empty());
  assert!(read_lights(&explosions, 0).is_empty());
}
