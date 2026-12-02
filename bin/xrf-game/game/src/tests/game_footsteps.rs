use xrf_game_movement::{MovementStep, WalkPace};
use xrf_gamemtl::{GameMtlFile, GameMtlMaterial, GameMtlPair};
use xrf_math::glam::Vec3;
use xrf_world::{WorldOneShotSound, WorldSoundKind};

use crate::sound::game_footsteps::GameFootsteps;

const ACTOR: u16 = 1;
const DIRT: u16 = 2;
const GLASS: u16 = 3;

/// Creates a material library where the actor steps on dirt with two sounds and has no glass pair.
fn create_materials() -> GameMtlFile {
  let mut dirt: GameMtlPair = GameMtlPair::new(0, u32::from(ACTOR), u32::from(DIRT));

  dirt.step_sounds = String::from("material\\dirt\\step\\dirt1,material\\dirt\\step\\dirt2");

  GameMtlFile::new(
    vec![
      GameMtlMaterial::new(u32::from(ACTOR), "creatures\\actor"),
      GameMtlMaterial::new(u32::from(DIRT), "materials\\dirt"),
      GameMtlMaterial::new(u32::from(GLASS), "materials\\glass"),
    ],
    vec![dirt],
  )
}

fn step(x: f32, ground: u16, pace: WalkPace) -> MovementStep {
  MovementStep {
    feet: Vec3::new(x, 0.0, 0.0),
    ground_material: ground,
    pace,
  }
}

#[test]
fn plays_each_step_from_the_listener_never_the_same_sound_twice_running() {
  let mut footsteps: GameFootsteps = GameFootsteps::of_materials(&create_materials(), 0.21, 7);
  let steps: Vec<WorldOneShotSound> = (0..6)
    .filter_map(|index| footsteps.hear(&step(index as f32, DIRT, WalkPace::Run)))
    .collect();

  assert_eq!(steps.len(), 6);
  assert!(
    steps
      .iter()
      .all(|step| step.is_2d && step.kind == WorldSoundKind::Footstep)
  );
  assert!((steps[0].volume - 0.9 * 0.21).abs() < 1e-6);
  // At the listener wherever the feet stand in the level: a 2D sound's place is from the listener, so the feet's own
  // would pan the step by where on the level the player is.
  assert!(steps.iter().all(|step| step.position == [0.0; 3]));
  assert!(steps.windows(2).all(|pair| pair[0].reference != pair[1].reference));
  assert!(
    steps
      .iter()
      .all(|step| step.reference.starts_with("material\\dirt\\step\\"))
  );
}

#[test]
fn walking_steps_softer_than_sprinting() {
  let mut footsteps: GameFootsteps = GameFootsteps::of_materials(&create_materials(), 1.0, 7);
  let walked: WorldOneShotSound = footsteps.hear(&step(0.0, DIRT, WalkPace::Walk)).expect("a step");
  let sprinted: WorldOneShotSound = footsteps.hear(&step(0.0, DIRT, WalkPace::Sprint)).expect("a step");

  assert!(walked.volume < sprinted.volume);
}

#[test]
fn plays_nothing_on_a_ground_with_no_step_sounds() {
  let mut footsteps: GameFootsteps = GameFootsteps::of_materials(&create_materials(), 1.0, 7);

  assert!(footsteps.hear(&step(0.0, GLASS, WalkPace::Run)).is_none());
  assert!(footsteps.hear_at_feet(&step(0.0, GLASS, WalkPace::Run)).is_none());
}

#[test]
fn places_steps_at_the_feet_while_the_listener_stands_elsewhere() {
  let mut footsteps: GameFootsteps = GameFootsteps::of_materials(&create_materials(), 0.21, 7);
  let heard: WorldOneShotSound = footsteps
    .hear_at_feet(&step(42.0, DIRT, WalkPace::Run))
    .expect("a step");

  assert!(!heard.is_2d);
  assert_eq!(heard.position, [42.0, 0.0, 0.0]);
  assert_eq!(heard.kind, WorldSoundKind::Footstep);
  assert!((heard.volume - 0.9 * 0.21).abs() < 1e-6);
}
