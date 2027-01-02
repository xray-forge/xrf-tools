//! Renderer reloads after a snapshot drops parts, and scene sharing.

use xrf_level_source::{
  LevelCollisionPart, LevelDetailsPart, LevelEnvironmentPart, LevelGraphPart, LevelLightsPart, LevelMapPart,
  LevelObjectMotionsPart, LevelPlacementsPart, LevelSectionsPart, LevelSpawnPart, LevelSpawnVisualsPart,
  LevelStartPart, LevelTexturesPart, LevelWeatherPart,
};
use xrf_session::{SessionId, SessionPart};
use xrf_world::{WorldLevelPart, WorldLevelParts};

use crate::parts::{LevelHemiPart, LevelParticlesPart};
use crate::render::LevelRenderParts;
use crate::sound::LevelSoundFilesPart;

fn parts(parts: &[WorldLevelPart]) -> WorldLevelParts {
  parts.iter().copied().collect()
}

#[test]
fn a_commit_leaving_every_part_reloads_nothing() {
  assert!(LevelRenderParts::select_reload(&[]).is_empty());
  assert!(
    LevelRenderParts::select_reload(&[LevelStartPart::NAME]).is_empty(),
    "where a viewer first stands draws nothing"
  );
  assert!(
    LevelRenderParts::select_reload(&[LevelMapPart::NAME]).is_empty(),
    "the map is the page's"
  );
  assert!(
    LevelRenderParts::select_reload(&[LevelTexturesPart::NAME]).is_empty(),
    "a texture come or gone is loaded afresh by the texture watcher"
  );
}

#[test]
fn what_a_render_read_recorded_reloads_that_package_alone() {
  for (part, reload) in [
    (LevelLightsPart::NAME, WorldLevelPart::Lights),
    (LevelParticlesPart::NAME, WorldLevelPart::Particles),
    (LevelWeatherPart::NAME, WorldLevelPart::Weather),
    (LevelObjectMotionsPart::NAME, WorldLevelPart::Motions),
    (LevelDetailsPart::NAME, WorldLevelPart::Grass),
    // Level objects feed both the helpers and the sound emitters.
    (LevelGraphPart::NAME, WorldLevelPart::Helpers),
    (LevelPlacementsPart::NAME, WorldLevelPart::Helpers),
  ] {
    assert_eq!(LevelRenderParts::select_reload(&[part]), parts(&[reload]), "{part}");
  }
}

#[test]
fn a_stale_part_reloads_only_the_packages_built_from_it() {
  assert_eq!(
    LevelRenderParts::select_reload(&[LevelEnvironmentPart::NAME]),
    parts(&[WorldLevelPart::Particles, WorldLevelPart::Weather])
  );
  assert_eq!(
    LevelRenderParts::select_reload(&[LevelSectionsPart::NAME]),
    parts(&[
      WorldLevelPart::Spawn,
      WorldLevelPart::Lights,
      WorldLevelPart::Helpers,
      WorldLevelPart::Particles
    ])
  );
  assert_eq!(
    LevelRenderParts::select_reload(&[LevelSpawnVisualsPart::NAME]),
    parts(&[WorldLevelPart::Spawn, WorldLevelPart::Lights, WorldLevelPart::Particles])
  );
  assert_eq!(
    LevelRenderParts::select_reload(&[LevelSoundFilesPart::NAME]),
    parts(&[WorldLevelPart::Weather, WorldLevelPart::Helpers]),
    "a sound file's distances size its emitter's sphere, and the weather plays its own files"
  );
  assert_eq!(
    LevelRenderParts::select_reload(&[LevelCollisionPart::NAME, LevelHemiPart::NAME]),
    parts(&[WorldLevelPart::Spawn, WorldLevelPart::Particles])
  );
  assert_eq!(
    LevelRenderParts::select_reload(&[LevelSpawnPart::NAME]),
    parts(&[
      WorldLevelPart::Spawn,
      WorldLevelPart::Lights,
      WorldLevelPart::Helpers,
      WorldLevelPart::Particles
    ])
  );
}

#[test]
fn a_levels_scene_is_named_by_its_session_alone() {
  let (session, other) = (SessionId::generate(), SessionId::generate());

  assert_eq!(
    LevelRenderParts::format_scene_key(session),
    LevelRenderParts::format_scene_key(session)
  );
  assert_ne!(
    LevelRenderParts::format_scene_key(session),
    LevelRenderParts::format_scene_key(other)
  );
}
