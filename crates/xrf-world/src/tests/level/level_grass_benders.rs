//! The level's grass benders: creatures near the camera and in view claim the ring's slot and ease to full strength,
//! shots take the first free slot and fade out, and a creature gone frees its slot.

use std::time::Duration;

use xrf_math::glam::Vec3;
use xrf_renderer_contract::{CameraFrame, RenderGrassBender};
use xrf_setting_schema::SettingSchema;

use crate::contract::settings::world_grass_settings::WorldGrassSettings;
use crate::host::object::world_host_grass_bender::WorldHostGrassBender;
use crate::host::object::world_host_grass_shot::WorldHostGrassShot;
use crate::level::grass::grass_view::GrassView;
use crate::level::grass::hosted_grass::HostedGrass;
use crate::level::grass::level_grass_benders::LevelGrassBenders;

const STEP: Duration = Duration::from_millis(100);

/// A creature at `position`, the camera standing at the origin looking down negative `z`.
fn creature(key: u64, position: Vec3) -> WorldHostGrassBender {
  WorldHostGrassBender { key, position }
}

fn advance(
  benders: &mut LevelGrassBenders,
  settings: &WorldGrassSettings,
  creatures: &[WorldHostGrassBender],
  shots: &[WorldHostGrassShot],
) -> Vec<RenderGrassBender> {
  benders.advance(
    &GrassView::new(settings, &CameraFrame::default()),
    HostedGrass {
      benders: creatures,
      shots,
    },
    STEP,
  )
}

#[test]
fn claims_a_slot_for_a_creature_ahead_and_eases_it_to_full_strength_by_the_settings_radius() {
  let settings: WorldGrassSettings = WorldGrassSettings::default();
  let mut benders: LevelGrassBenders = LevelGrassBenders::new();
  let ahead: [WorldHostGrassBender; 1] = [creature(4, Vec3::new(0.0, 0.0, -5.0))];
  let first: Vec<RenderGrassBender> = advance(&mut benders, &settings, &ahead, &[]);

  assert_eq!(first.len(), 1);
  assert_eq!(first[0].position, Vec3::new(0.0, 0.0, -5.0));
  assert_eq!((first[0].direction, first[0].reach), (None, None));
  // Twice a second, eased by at most half the gap: a tenth from nothing.
  assert!((first[0].strength - 0.1).abs() < 1e-6, "{first:?}");

  let moved: [WorldHostGrassBender; 1] = [creature(4, Vec3::new(1.0, 0.0, -5.0))];
  let mut last: Vec<RenderGrassBender> = Vec::new();

  for _ in 0..40 {
    last = advance(&mut benders, &settings, &moved, &[]);
  }

  assert_eq!(last[0].position, Vec3::new(1.0, 0.0, -5.0), "follows it between checks");
  // A fifth of the gap a step once within half of it: near full strength, never past it.
  assert!(last[0].strength > 0.999 && last[0].strength <= 1.0, "{last:?}");
}

#[test]
fn claims_nothing_for_a_creature_behind_the_camera_or_past_the_distance() {
  let settings: WorldGrassSettings = WorldGrassSettings::default();
  let mut benders: LevelGrassBenders = LevelGrassBenders::new();
  let out_of_reach: [WorldHostGrassBender; 2] = [
    creature(1, Vec3::new(0.0, 0.0, 5.0)),
    creature(2, Vec3::new(0.0, 0.0, -50.0)),
  ];

  assert!(advance(&mut benders, &settings, &out_of_reach, &[]).is_empty());
}

#[test]
fn frees_a_gone_creatures_slot() {
  let settings: WorldGrassSettings = WorldGrassSettings::default();
  let mut benders: LevelGrassBenders = LevelGrassBenders::new();
  let ahead: [WorldHostGrassBender; 1] = [creature(4, Vec3::new(0.0, 0.0, -5.0))];

  assert_eq!(advance(&mut benders, &settings, &ahead, &[]).len(), 1);
  assert!(advance(&mut benders, &settings, &[], &[]).is_empty(), "gone");
}

#[test]
fn holds_its_settings_to_their_bounds() {
  let mut settings: WorldGrassSettings = WorldGrassSettings {
    benders: 99,
    distance: f32::NAN,
    shot_strength: 2.0,
    shot_radius: -1.0,
  };

  settings.hold_to_bounds();

  assert_eq!(settings.benders as usize, RenderGrassBender::LIMIT);
  assert_eq!(
    (settings.distance, settings.shot_strength, settings.shot_radius),
    (0.0, 1.0, 0.0)
  );
}

#[test]
fn takes_no_more_slots_than_the_settings_let_bend() {
  let two: WorldGrassSettings = WorldGrassSettings {
    benders: 2,
    ..WorldGrassSettings::default()
  };
  let mut benders: LevelGrassBenders = LevelGrassBenders::new();
  let three: Vec<WorldHostGrassBender> = (1..=3)
    .map(|key| creature(key, Vec3::new(key as f32, 0.0, -5.0)))
    .collect();
  let bent: Vec<RenderGrassBender> = advance(&mut benders, &two, &three, &[]);

  // The third tries the ring's first slot again, held by the first.
  assert_eq!(
    bent.iter().map(|bender| bender.position.x).collect::<Vec<f32>>(),
    [1.0, 2.0]
  );
}

#[test]
fn pushes_the_grass_ahead_of_a_shot_over_its_radius_then_fades_it_out() {
  let settings: WorldGrassSettings = WorldGrassSettings::default();
  let mut benders: LevelGrassBenders = LevelGrassBenders::new();
  let shot: [WorldHostGrassShot; 1] = [WorldHostGrassShot {
    key: 9,
    position: Vec3::new(0.0, 1.0, -1.5),
    direction: Vec3::NEG_Z,
  }];
  let first: Vec<RenderGrassBender> = advance(&mut benders, &settings, &[], &shot);

  assert_eq!(first.len(), 1);
  assert_eq!(first[0].direction, Some(Vec3::NEG_Z));
  // Twenty times a second, its whole radius within the step.
  assert_eq!(first[0].reach, Some(2.0));
  assert!(first[0].strength > 0.3, "rises past its target in one step: {first:?}");

  let mut frames: u32 = 1;

  while !advance(&mut benders, &settings, &[], &[]).is_empty() {
    frames += 1;
    assert!(frames < 20, "fades out");
  }
}
