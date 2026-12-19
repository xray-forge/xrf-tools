use std::collections::BTreeSet;
use std::sync::Arc;
use std::time::{Duration, Instant};

use xrf_renderer_contract::{
  LevelPart, LevelParts, RenderAssetSource, RenderLoadReport, RenderSceneId, RenderStreamingProgress,
  RenderTextureGroup, RenderTextureState,
};

use crate::frame::time_slicing::time_slice_scheduler::TimeSliceScheduler;
use crate::scene::level::load::level_load::LevelLoad;
use crate::scene::texture::texture_cache::TextureCache;
use crate::scene::texture::texture_role::TextureRole;
use crate::scene::texture::texture_upload_pace::TextureUploadPace;
use crate::tests::support::test_context::create_test_context;
use crate::tests::support::test_source::EmptySource;
use crate::tests::support::test_workers::create_workers;

/// The world's word that every part streamed.
fn all_read() -> RenderStreamingProgress {
  RenderStreamingProgress {
    done: LevelPart::LOADED.into_iter().fold(LevelParts::NONE, LevelParts::with),
    ..RenderStreamingProgress::default()
  }
}

// The world counts a sector streamed once posted; the scene takes them in over frames while the level opens.
#[test]
fn waits_for_the_posted_sectors_to_be_taken_in() {
  let Some(context) = create_test_context("to settle textures on") else {
    return;
  };
  let textures: TextureCache = TextureCache::new(&context.device, &context.queue, &create_workers());
  let mut load: LevelLoad = LevelLoad::new(Instant::now());

  load.advance(all_read(), (2, 1_000), &[], &textures);
  assert!(!load.has_stood_ready(), "two sectors still wait");
  assert!(load.is_opening());

  load.advance(all_read(), (0, 0), &[], &textures);
  assert!(load.has_stood_ready());
  assert!(!load.is_opening());
}

// A level whose texture cannot be read opens all the same, the texture given up on; a failed sector counts as streamed
// on the world's side.
#[test]
fn stands_ready_with_a_texture_given_up_on() {
  let Some(context) = create_test_context("to settle textures on") else {
    return;
  };
  let source: Arc<dyn RenderAssetSource> = Arc::new(EmptySource);
  let mut textures: TextureCache = TextureCache::new(&context.device, &context.queue, &create_workers());
  let mut load: LevelLoad = LevelLoad::new(Instant::now());
  let slot: u32 = textures.request("absent", TextureRole::Base, &source, &mut BTreeSet::new());
  let started: Instant = Instant::now();

  while textures.describe(&[slot], RenderTextureGroup::Surfaces)[0].state == RenderTextureState::Loading
    && started.elapsed() < Duration::from_secs(10)
  {
    textures.update(
      &context.device,
      &context.queue,
      &mut TimeSliceScheduler::new(),
      TextureUploadPace::Loading,
    );
    std::thread::sleep(Duration::from_millis(5));
  }

  load.advance(all_read(), (0, 0), &[slot], &textures);
  assert!(load.has_stood_ready());
}

// A load that never settles gives its level back to its views before the game's loading view gives way.
#[test]
fn stops_opening_after_its_bound_though_never_ready() {
  let Some(made) = Instant::now().checked_sub(Duration::from_secs(31)) else {
    return;
  };

  assert!(!LevelLoad::new(made).is_opening());
  assert!(LevelLoad::new(Instant::now()).is_opening());
}

// Uploads are paced by it: a model spawned into a standing level brings textures of its own, which must not be taken in
// at an opening's pace.
#[test]
fn has_stood_ready_whatever_is_asked_for_later() {
  let Some(context) = create_test_context("to ask for textures on") else {
    return;
  };
  let source: Arc<dyn RenderAssetSource> = Arc::new(EmptySource);
  let mut textures: TextureCache = TextureCache::new(&context.device, &context.queue, &create_workers());
  let mut load: LevelLoad = LevelLoad::new(Instant::now());
  let read: RenderStreamingProgress = all_read();

  load.advance(RenderStreamingProgress::default(), (0, 0), &[], &textures);
  assert!(!load.has_stood_ready(), "its parts are still read");

  load.advance(read, (0, 0), &[], &textures);
  assert!(load.has_stood_ready());

  let later: u32 = textures.request("later", TextureRole::Base, &source, &mut BTreeSet::new());

  load.advance(read, (0, 0), &[later], &textures);
  assert!(
    !load.is_ready([later], &textures),
    "the texture asked for later still loads"
  );
  assert!(load.has_stood_ready());
}

#[test]
fn reports_the_models_the_world_has_read() {
  let Some(context) = create_test_context("to settle textures on") else {
    return;
  };
  let textures: TextureCache = TextureCache::new(&context.device, &context.queue, &create_workers());
  let mut load: LevelLoad = LevelLoad::new(Instant::now());

  load.advance(
    RenderStreamingProgress {
      models: 120,
      models_total: 949,
      ..RenderStreamingProgress::default()
    },
    (0, 0),
    &[],
    &textures,
  );

  let report: RenderLoadReport = load.describe(RenderSceneId(1), &[], &textures);

  assert_eq!((report.models, report.models_total), (120, 949));
}
