// A level's zones' sounds against `CCustomZone` and `CZoneCampfire`.

use std::time::Duration;

use xrf_collections::{HashMap, HashSet};
use xrf_engine_target::XrayEngine;
use xrf_math::glam::{Mat4, Vec3};
use xrf_renderer_contract::RenderMotionPose;

use crate::contract::sound::world_sound_kind::WorldSoundKind;
use crate::host::sound::level::world_zone_sound::WorldZoneSound;
use crate::level::effects::campfire_frame::CampfireFrame;
use crate::level::effects::campfire_state::CampfireState;
use crate::level::effects::level_campfires::LevelCampfires;
use crate::sound::emitters::live_emitter::LiveEmitter;
use crate::sound::emitters::sound_emitters::SoundEmitters;
use crate::sound::schedule::zone_sounds::ZoneSounds;
use crate::sound::schedule::zone_states::ZoneStates;
use crate::tests::sound::{found, missing, seconds};

#[derive(Default)]
struct States {
  campfires: LevelCampfires,
  /// The zones whose slow mode stops their idle, by id.
  stopped: HashSet<u16>,
  poses: HashMap<String, RenderMotionPose>,
}

impl ZoneStates for States {
  fn get_campfire(&mut self, id: u16) -> CampfireFrame {
    self.campfires.get_frame(id)
  }

  fn is_idle_stopped(&self, id: u16) -> bool {
    self.stopped.contains(&id)
  }

  fn get_pose(&mut self, motion: &str) -> Option<RenderMotionPose> {
    self.poses.get(motion).copied()
  }
}

/// A motion's pose at `place`, going at `velocity`.
fn pose(place: Vec3, velocity: Vec3) -> RenderMotionPose {
  RenderMotionPose {
    transform: Mat4::from_translation(place),
    velocity,
  }
}

fn anomaly() -> WorldZoneSound {
  WorldZoneSound {
    id: 4,
    object: Some(40),
    position: [0.0; 3],
    idle: Some(found("anomaly\\hum", 3)),
    is_campfire: false,
    disabled: None,
    motion: None,
  }
}

fn campfire() -> WorldZoneSound {
  WorldZoneSound {
    id: 7,
    object: Some(70),
    idle: Some(found("ambient\\fire", 3)),
    is_campfire: true,
    disabled: Some(found("ambient\\fire_out", 3)),
    ..anomaly()
  }
}

// Leaves out what fades after a stop.
fn playing(emitters: &SoundEmitters, now: Duration) -> Vec<LiveEmitter> {
  emitters
    .iter_playing(now)
    .filter(|live| live.emitter.stop.is_none())
    .cloned()
    .collect()
}

fn sounds_of(emitters: &SoundEmitters, now: Duration) -> Vec<String> {
  playing(emitters, now)
    .into_iter()
    .map(|live| live.emitter.sound.to_string())
    .collect()
}

#[test]
fn hums_from_the_first_frame_looped_at_the_zone_as_its_object() {
  let mut zones: ZoneSounds = ZoneSounds::new(vec![anomaly()]);
  let mut emitters: SoundEmitters = SoundEmitters::default();

  zones.update(
    &mut emitters,
    XrayEngine::Vanilla,
    &mut States::default(),
    Duration::ZERO,
  );

  let hum: Vec<LiveEmitter> = playing(&emitters, Duration::ZERO);

  assert_eq!(hum.len(), 1);
  assert!(hum[0].emitter.is_looped);
  assert_eq!(hum[0].kind, WorldSoundKind::Anomaly);
  assert_eq!(hum[0].object, Some(40));
  assert_eq!(hum[0].emitter.position, [0.0; 3]);
}

// The idle stops while its zone's slow mode stops it and plays afresh once it no longer does (`StopIdleParticles`,
// `PlayIdleParticles`).
#[test]
fn falls_silent_while_its_zones_slow_mode_stops_its_idle() {
  let mut zones: ZoneSounds = ZoneSounds::new(vec![anomaly()]);
  let mut emitters: SoundEmitters = SoundEmitters::default();
  let mut states: States = States::default();

  zones.update(&mut emitters, XrayEngine::Extended, &mut states, Duration::ZERO);

  let near: u64 = playing(&emitters, Duration::ZERO)[0].emitter.id;

  states.stopped.insert(4);
  zones.update(&mut emitters, XrayEngine::Extended, &mut states, seconds(2));
  emitters.retire(seconds(2));
  assert!(playing(&emitters, seconds(2)).is_empty());
  // A stopped idle fades out over a tenth of a second rather than cuts.
  assert!(emitters.is_playing(near, Duration::from_millis(2099)));
  assert!(!emitters.is_playing(near, Duration::from_millis(2100)));

  states.stopped.clear();
  zones.update(&mut emitters, XrayEngine::Extended, &mut states, seconds(3));

  let back: Vec<LiveEmitter> = playing(&emitters, seconds(3));

  assert_eq!(back.len(), 1);
  assert_ne!(back[0].emitter.id, near);
}

#[test]
fn moves_a_torrid_zones_sound_with_its_motion() {
  let mut zones: ZoneSounds = ZoneSounds::new(vec![WorldZoneSound {
    motion: Some(String::from("torrid_path")),
    ..anomaly()
  }]);
  let mut emitters: SoundEmitters = SoundEmitters::default();
  let mut states: States = States::default();

  states
    .poses
    .insert(String::from("torrid_path"), pose(Vec3::new(1.0, 2.0, 3.0), Vec3::X));
  zones.update(&mut emitters, XrayEngine::Extended, &mut states, Duration::ZERO);

  let id: u64 = playing(&emitters, Duration::ZERO)[0].emitter.id;

  assert_eq!(playing(&emitters, Duration::ZERO)[0].emitter.position, [1.0, 2.0, 3.0]);
  assert_eq!(playing(&emitters, Duration::ZERO)[0].emitter.velocity, [1.0, 0.0, 0.0]);

  states
    .poses
    .insert(String::from("torrid_path"), pose(Vec3::new(4.0, 2.0, 3.0), Vec3::NEG_Z));
  zones.update(&mut emitters, XrayEngine::Extended, &mut states, seconds(1));

  let moved: Vec<LiveEmitter> = playing(&emitters, seconds(1));

  assert_eq!(moved[0].emitter.id, id);
  assert_eq!(moved[0].emitter.position, [4.0, 2.0, 3.0]);
  // As fast as its motion goes along its path, never the leap from where it stood a frame before.
  assert_eq!(moved[0].emitter.velocity, [0.0, 0.0, -1.0]);
}

// Put out, the idle stops half a second into the turn; lit again, the idle waits for the turn's last second.
#[test]
fn switches_a_campfires_sounds_as_it_is_put_out_and_lit_again() {
  let mut zones: ZoneSounds = ZoneSounds::new(vec![campfire()]);
  let mut emitters: SoundEmitters = SoundEmitters::default();
  let mut states: States = States::default();
  let mut step = |state: CampfireState, millis: u64| -> Vec<String> {
    let now: Duration = Duration::from_millis(millis);

    states.campfires.prepare(state, now);
    zones.update(&mut emitters, XrayEngine::Vanilla, &mut states, now);
    emitters.retire(now);

    sounds_of(&emitters, now)
  };

  assert_eq!(step(CampfireState::Lit, 0), ["ambient\\fire"]);
  assert_eq!(step(CampfireState::Out, 10_000), ["ambient\\fire", "ambient\\fire_out"]);
  assert_eq!(step(CampfireState::Out, 10_400), ["ambient\\fire", "ambient\\fire_out"]);
  assert_eq!(step(CampfireState::Out, 10_600), ["ambient\\fire_out"]);
  assert_eq!(step(CampfireState::Out, 15_000), ["ambient\\fire_out"]);
  assert_eq!(step(CampfireState::Lit, 20_000), Vec::<String>::new());
  assert_eq!(step(CampfireState::Lit, 21_000), Vec::<String>::new());
  assert_eq!(step(CampfireState::Lit, 22_100), ["ambient\\fire"]);
}

// The level's clock runs ahead of the engine's after a long frame: the idle still follows the campfire's own turn.
#[test]
fn stops_a_campfires_idle_by_its_turn_however_far_the_levels_clock_ran_ahead() {
  let mut zones: ZoneSounds = ZoneSounds::new(vec![campfire()]);
  let mut emitters: SoundEmitters = SoundEmitters::default();
  let mut states: States = States::default();
  let mut step = |state: CampfireState, millis: u64| -> Vec<String> {
    let engine: Duration = Duration::from_millis(millis);
    let level: Duration = engine + seconds(5);

    states.campfires.prepare(state, engine);
    zones.update(&mut emitters, XrayEngine::Vanilla, &mut states, level);
    emitters.retire(level);

    sounds_of(&emitters, level)
  };

  assert_eq!(step(CampfireState::Lit, 0), ["ambient\\fire"]);
  assert_eq!(step(CampfireState::Out, 10_000), ["ambient\\fire", "ambient\\fire_out"]);
  assert_eq!(step(CampfireState::Out, 10_600), ["ambient\\fire_out"]);
  assert_eq!(step(CampfireState::Lit, 20_000), Vec::<String>::new());
  assert_eq!(step(CampfireState::Lit, 22_100), ["ambient\\fire"]);
}

#[test]
fn loops_the_disabled_sound_of_a_campfire_out_from_the_first() {
  let mut zones: ZoneSounds = ZoneSounds::new(vec![campfire()]);
  let mut emitters: SoundEmitters = SoundEmitters::default();
  let mut states: States = States::default();

  states.campfires.prepare(CampfireState::Out, Duration::ZERO);
  zones.update(&mut emitters, XrayEngine::Extended, &mut states, Duration::ZERO);

  let out: Vec<LiveEmitter> = playing(&emitters, Duration::ZERO);

  assert_eq!(out.len(), 1);
  assert_eq!(&*out[0].emitter.sound, "ambient\\fire_out");
  assert_eq!(out[0].kind, WorldSoundKind::Campfire);
  assert!(out[0].emitter.is_looped);
}

#[test]
fn quiets_a_lit_campfire_its_slow_mode_stops() {
  let mut zones: ZoneSounds = ZoneSounds::new(vec![campfire()]);
  let mut emitters: SoundEmitters = SoundEmitters::default();
  let mut states: States = States::default();

  zones.update(&mut emitters, XrayEngine::Extended, &mut states, Duration::ZERO);
  assert_eq!(sounds_of(&emitters, Duration::ZERO), ["ambient\\fire"]);

  states.stopped.insert(7);
  zones.update(&mut emitters, XrayEngine::Extended, &mut states, seconds(1));
  emitters.retire(seconds(1));
  assert!(sounds_of(&emitters, seconds(1)).is_empty());
}

#[test]
fn plays_nothing_for_a_missing_idle_sound() {
  let mut zones: ZoneSounds = ZoneSounds::new(vec![WorldZoneSound {
    idle: Some(missing("anomaly\\gone")),
    ..anomaly()
  }]);
  let mut emitters: SoundEmitters = SoundEmitters::default();

  zones.update(
    &mut emitters,
    XrayEngine::Vanilla,
    &mut States::default(),
    Duration::ZERO,
  );

  assert!(playing(&emitters, Duration::ZERO).is_empty());
}
