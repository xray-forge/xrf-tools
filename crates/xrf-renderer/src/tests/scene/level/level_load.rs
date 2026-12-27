use std::sync::Arc;
use std::time::{Duration, Instant};

use xrf_collections::BTreeSet;
use xrf_renderer_contract::{
  LevelPart, LevelParts, RenderAssetSource, RenderLoadReport, RenderSceneId, RenderStreamingProgress,
  RenderTextureGroup, RenderTextureState,
};

use crate::scene::level::load::level_audit::LevelAudit;
use crate::scene::level::load::level_backlog::LevelBacklog;
use crate::scene::level::load::level_load::LevelLoad;
use crate::scene::level::load::level_load_blocker::LevelLoadBlocker;
use crate::scene::texture::texture_cache::TextureCache;
use crate::scene::texture::texture_role::TextureRole;
use crate::tests::support::test_context::create_test_context;
use crate::tests::support::test_source::EmptySource;
use crate::tests::support::test_textures::update_textures;
use crate::tests::support::test_workers::create_workers;

fn all_read() -> RenderStreamingProgress {
  RenderStreamingProgress {
    done: LevelPart::LOADED.into_iter().fold(LevelParts::NONE, LevelParts::with),
    ..RenderStreamingProgress::default()
  }
}

// The world counts a sector as streamed once posted, and a skeleton once read, while the scene builds their structures
// over frames. Each blocks the level and is reported until none is left.
#[test]
fn waits_for_its_sectors_skeletons_and_structures_saying_what_holds_it() {
  let Some(context) = create_test_context("to settle textures on") else {
    return;
  };
  let textures: TextureCache = TextureCache::new(&context.device, &context.queue, &create_workers());
  let mut load: LevelLoad = LevelLoad::new(Instant::now());
  let posing = |skeletons: u32| RenderStreamingProgress {
    skeletons,
    ..all_read()
  };
  let backlog = |sectors: u32, structures: u32| LevelBacklog {
    updates: 0,
    sectors,
    bytes: u64::from(sectors) * 500,
    structures,
    staged: LevelParts::NONE,
  };

  load.advance(posing(3), backlog(2, 4), &[], &textures);
  assert_eq!(
    load.describe_pending(&[], &textures),
    "2 sectors to take in, 3 skeletons being read, 4 acceleration structures to build"
  );
  assert!(load.is_opening());

  load.advance(posing(0), backlog(0, 1), &[], &textures);
  assert!(!load.has_been_ready(), "a structure still to build");

  load.advance(posing(1), backlog(0, 0), &[], &textures);
  assert!(!load.has_been_ready(), "a skeleton still read");

  load.advance(
    posing(0),
    LevelBacklog {
      updates: 5,
      ..backlog(0, 0)
    },
    &[],
    &textures,
  );
  assert_eq!(load.describe_pending(&[], &textures), "5 updates to apply");
  assert!(!load.has_been_ready(), "an update still to apply");

  load.advance(posing(0), backlog(0, 0), &[], &textures);
  assert!(load.has_been_ready());
  assert!(!load.is_opening());
}

// The world counts a part as read before the scene has built it, and the first frames must not lack it. Helpers read
// again later are drawn as they were meanwhile, so the level stays ready.
#[test]
fn waits_for_the_parts_it_builds_after_they_are_read() {
  let Some(context) = create_test_context("to settle textures on") else {
    return;
  };
  let textures: TextureCache = TextureCache::new(&context.device, &context.queue, &create_workers());
  let staging = |part: LevelPart| LevelBacklog {
    staged: LevelParts::NONE.with(part),
    ..LevelBacklog::default()
  };

  for part in [LevelPart::Grass, LevelPart::Helpers] {
    let mut load: LevelLoad = LevelLoad::new(Instant::now());

    load.advance(all_read(), staging(part), &[], &textures);
    assert!(!load.has_been_ready(), "{part:?}");

    load.advance(all_read(), LevelBacklog::default(), &[], &textures);
    assert!(load.has_been_ready(), "{part:?}");

    load.advance(all_read(), staging(part), &[], &textures);
    assert_eq!(load.is_ready([0; 0], &textures), part == LevelPart::Helpers, "{part:?}");
  }
}

// A level that stops opening unready reports once what still blocks it, since it then streams at play's pace.
#[test]
fn notes_once_what_holds_a_level_that_stops_opening_unready() {
  let Some(context) = create_test_context("to settle textures on") else {
    return;
  };
  let textures: TextureCache = TextureCache::new(&context.device, &context.queue, &create_workers());
  let mut load: LevelLoad = LevelLoad::new(Instant::now() - Duration::from_secs(31));
  let backlog: LevelBacklog = LevelBacklog {
    sectors: 1,
    ..LevelBacklog::default()
  };

  assert!(!load.is_opening(), "past its bound");
  assert!(!load.has_warned_timeout());

  load.advance(all_read(), backlog, &[], &textures);
  assert!(load.has_warned_timeout(), "warned on its first frame past the timeout");
  assert!(!load.has_been_ready());
}

// Work that blocks a level soon after it was ready is reported as late, once a kind; past the span nothing is.
#[test]
fn audits_each_kind_of_hold_once_within_its_span_after_ready() {
  let mut audit: LevelAudit = LevelAudit::default();
  let second: Duration = Duration::from_secs(1);

  audit.audit(
    second,
    vec![LevelLoadBlocker::Skeletons(2), LevelLoadBlocker::Textures(5)],
  );
  audit.audit(
    second * 2,
    vec![LevelLoadBlocker::Textures(9), LevelLoadBlocker::Part(LevelPart::Grass)],
  );

  assert_eq!(
    audit.list_late(),
    [
      LevelLoadBlocker::Skeletons(2),
      LevelLoadBlocker::Textures(5),
      LevelLoadBlocker::Part(LevelPart::Grass)
    ],
    "the first of each kind"
  );
  assert!(audit.is_auditing(second * 4));

  audit.audit(LevelAudit::SPAN, Vec::new());
  audit.audit(LevelAudit::SPAN, vec![LevelLoadBlocker::Structures(1)]);

  assert!(!audit.is_auditing(second));
  assert_eq!(audit.list_late().len(), 3, "nothing past the span");
}

// A level whose texture cannot be read still opens; a failed sector counts as streamed on the world's side.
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
    update_textures(&mut textures, &context);
    std::thread::sleep(Duration::from_millis(5));
  }

  load.advance(all_read(), LevelBacklog::default(), &[slot], &textures);
  assert!(load.has_been_ready());
}

// A load that never settles gives its level back to its views before the game's loading view gives up.
#[test]
fn stops_opening_after_its_bound_though_never_ready() {
  let Some(made) = Instant::now().checked_sub(Duration::from_secs(31)) else {
    return;
  };

  assert!(!LevelLoad::new(made).is_opening());
  assert!(LevelLoad::new(Instant::now()).is_opening());
}

// Uploads are paced by it: a model spawned into a running level brings textures that must not be taken at an opening's
// pace.
#[test]
fn has_been_ready_whatever_is_asked_for_later() {
  let Some(context) = create_test_context("to ask for textures on") else {
    return;
  };
  let source: Arc<dyn RenderAssetSource> = Arc::new(EmptySource);
  let mut textures: TextureCache = TextureCache::new(&context.device, &context.queue, &create_workers());
  let mut load: LevelLoad = LevelLoad::new(Instant::now());
  let read: RenderStreamingProgress = all_read();

  load.advance(
    RenderStreamingProgress::default(),
    LevelBacklog::default(),
    &[],
    &textures,
  );
  assert!(!load.has_been_ready(), "its parts are still read");

  load.advance(read, LevelBacklog::default(), &[], &textures);
  assert!(load.has_been_ready());

  let later: u32 = textures.request("later", TextureRole::Base, &source, &mut BTreeSet::new());

  load.advance(read, LevelBacklog::default(), &[later], &textures);
  assert!(
    !load.is_ready([later], &textures),
    "the texture asked for later still loads"
  );
  assert!(load.has_been_ready());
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
    LevelBacklog::default(),
    &[],
    &textures,
  );

  let report: RenderLoadReport = load.describe(RenderSceneId(1), &[], &textures);

  assert_eq!((report.models, report.models_total), (120, 949));
}
