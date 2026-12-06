use xrf_game_objects::StateHasher;
use xrf_math::glam::Vec3;

use crate::tests::fixtures::{GRAVEL, METAL, VOID, contact, sounds, step};
use crate::{MaterialContactKind, MaterialSounds, MaterialSoundsConfig, SoundCue, SoundCueKind};

const WALK: MaterialContactKind = MaterialContactKind::Step { power: 0.25 };

#[test]
fn plays_a_step_sound_of_the_ground_above_the_feet_at_the_step_power() {
  let cues: Vec<SoundCue> = step(&mut sounds(), 1, &[contact(WALK, Some(GRAVEL))]);

  assert_eq!(cues.len(), 1);
  assert_eq!(cues[0].kind, SoundCueKind::Footstep);
  assert!(cues[0].reference.starts_with("gravel_"), "{}", cues[0].reference);
  assert_eq!(cues[0].position, Vec3::new(1.0, 2.5, 3.0));
  assert_eq!(cues[0].volume, 0.25);
}

#[test]
fn never_repeats_the_last_step_sound_on_the_same_ground() {
  let mut sounds: MaterialSounds = sounds();
  let picks: Vec<String> = (0..64)
    .map(|tick| {
      step(&mut sounds, tick, &[contact(WALK, Some(GRAVEL))])
        .remove(0)
        .reference
    })
    .collect();

  assert!(picks.windows(2).all(|pair| pair[0] != pair[1]), "{picks:?}");
  assert!(
    ["gravel_1", "gravel_2", "gravel_3"]
      .iter()
      .all(|name| picks.iter().any(|pick| pick == name))
  );
}

#[test]
fn repeats_a_lone_step_sound() {
  let mut sounds: MaterialSounds = sounds();

  for tick in 0..3 {
    let cues: Vec<SoundCue> = step(&mut sounds, tick, &[contact(WALK, Some(METAL))]);

    assert_eq!(cues[0].reference, "metal_1");
  }
}

#[test]
fn chooses_alike_from_the_same_seed_and_tick() {
  let contacts = [
    contact(WALK, Some(GRAVEL)),
    contact(MaterialContactKind::Jump, Some(GRAVEL)),
  ];
  let first: Vec<SoundCue> = step(&mut sounds(), 7, &contacts);
  let second: Vec<SoundCue> = step(&mut sounds(), 7, &contacts);

  assert_eq!(first, second);
}

#[test]
fn sounds_a_jump_as_a_running_step() {
  let cues: Vec<SoundCue> = step(&mut sounds(), 1, &[contact(MaterialContactKind::Jump, Some(GRAVEL))]);

  assert_eq!(cues.len(), 1);
  assert_eq!(cues[0].kind, SoundCueKind::Footstep);
  assert_eq!(cues[0].volume, MaterialSounds::JUMP_POWER);
}

#[test]
fn sounds_a_soft_landing_as_a_running_step() {
  let landing = MaterialContactKind::Landing { speed: 3.0 };
  let cues: Vec<SoundCue> = step(&mut sounds(), 1, &[contact(landing, Some(GRAVEL))]);

  assert_eq!(cues.len(), 1);
  assert_eq!(cues[0].volume, MaterialSounds::SOFT_LANDING_POWER);
}

#[test]
fn sounds_a_hard_landing_as_a_sprinting_step_with_an_impact_by_its_speed() {
  let landing = MaterialContactKind::Landing { speed: 8.0 };
  let cues: Vec<SoundCue> = step(&mut sounds(), 1, &[contact(landing, Some(GRAVEL))]);
  let config: MaterialSoundsConfig = MaterialSoundsConfig::default();

  assert_eq!(cues.len(), 2);
  assert_eq!(cues[0].kind, SoundCueKind::Footstep);
  assert_eq!(cues[0].volume, MaterialSounds::HARD_LANDING_POWER);
  assert_eq!(cues[1].kind, SoundCueKind::Impact);
  assert!(cues[1].reference.starts_with("gravel_hit_"), "{}", cues[1].reference);
  assert_eq!(
    cues[1].volume,
    config.collide_min_volume + 8.0 * (config.collide_max_volume - config.collide_min_volume) / 14_980.0
  );
}

#[test]
fn lands_hard_without_an_impact_on_ground_without_collide_sounds() {
  let landing = MaterialContactKind::Landing { speed: 8.0 };
  let cues: Vec<SoundCue> = step(&mut sounds(), 1, &[contact(landing, Some(METAL))]);

  assert_eq!(cues.len(), 1);
  assert_eq!(cues[0].kind, SoundCueKind::Footstep);
}

#[test]
fn stays_silent_on_ground_without_sounds_or_material() {
  let contacts = [contact(WALK, Some(VOID)), contact(WALK, None)];

  assert!(step(&mut sounds(), 1, &contacts).is_empty());
}

#[test]
fn digests_the_last_step_sound() {
  let mut walked: MaterialSounds = sounds();

  step(&mut walked, 1, &[contact(WALK, Some(GRAVEL))]);

  assert_ne!(StateHasher::hash_of(&walked), StateHasher::hash_of(&sounds()));
}

#[test]
fn refuses_to_step_without_the_hooks() {
  let mut cues: Vec<SoundCue> = Vec::new();
  let result = xrf_game_loop::LoopSystem::step(
    &mut sounds(),
    &xrf_game_loop::LoopTime::new(std::time::Duration::from_millis(10)),
    crate::MaterialSoundsContext {
      random: &mut xrf_game_world::RandomStreams::new(0),
      contacts: &[contact(WALK, Some(GRAVEL))],
      hooks: &xrf_game_hooks::HookRegistry::default(),
      cues: &mut cues,
    },
  );

  assert!(result.is_err());
  assert!(cues.is_empty());
}
