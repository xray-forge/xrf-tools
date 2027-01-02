use std::sync::Arc;
use std::time::{Duration, Instant};

use xrf_collections::BTreeSet;
use xrf_renderer_contract::{
  RenderAssetSource, RenderContentKind, RenderLoadReport, RenderSceneId, RenderStreamingProgress, RenderTextureGroup,
  RenderTextureState,
};

use crate::fixtures::test_context::create_test_context;
use crate::fixtures::test_source::EmptySource;
use crate::fixtures::test_workers::create_workers;
use crate::scene::level::load::scene_audit::SceneAudit;
use crate::scene::level::load::scene_backlog::SceneBacklog;
use crate::scene::level::load::scene_load::SceneLoad;
use crate::scene::level::load::scene_load_blocker::SceneLoadBlocker;
use crate::scene::texture::texture_cache::TextureCache;
use crate::scene::texture::texture_role::TextureRole;
use crate::tests::support::test_textures::update_textures;

// The world counts a sector as streamed once posted, and a skeleton once read, while the scene builds their structures
// over frames. Each blocks the level and is reported until none is left.
#[test]
fn waits_for_its_sectors_skeletons_and_structures_saying_what_holds_it() {
  let Some(context) = create_test_context("to settle textures on") else {
    return;
  };
  let textures: TextureCache = TextureCache::new(&context.device, &context.queue, &create_workers());
  let mut load: SceneLoad = SceneLoad::new(Instant::now());
  let posing = |skeletons: u32| RenderStreamingProgress {
    skeletons,
    ..RenderStreamingProgress::default()
  };
  let backlog = |sectors: u32, structures: u32| SceneBacklog {
    updates: 0,
    sectors,
    bytes: u64::from(sectors) * 500,
    structures,
    staged: Vec::new(),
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
    SceneBacklog {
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

// The world counts content as sent before the scene has built it, and the first frames must not lack it. Helpers read
// again later are drawn as they were meanwhile, so the level stays ready.
#[test]
fn waits_for_the_content_it_builds_after_it_is_sent() {
  let Some(context) = create_test_context("to settle textures on") else {
    return;
  };
  let textures: TextureCache = TextureCache::new(&context.device, &context.queue, &create_workers());
  let staging = |kind: RenderContentKind| SceneBacklog {
    staged: vec![kind],
    ..SceneBacklog::default()
  };

  for kind in [RenderContentKind::Grass, RenderContentKind::Helpers] {
    let mut load: SceneLoad = SceneLoad::new(Instant::now());

    load.advance(RenderStreamingProgress::default(), staging(kind), &[], &textures);
    assert!(!load.has_been_ready(), "{kind:?}");

    load.advance(
      RenderStreamingProgress::default(),
      SceneBacklog::default(),
      &[],
      &textures,
    );
    assert!(load.has_been_ready(), "{kind:?}");

    load.advance(RenderStreamingProgress::default(), staging(kind), &[], &textures);
    assert_eq!(
      load.is_ready([0; 0], &textures),
      kind == RenderContentKind::Helpers,
      "{kind:?}"
    );
  }
}

// A level that stops opening unready reports once what still blocks it, since it then streams at play's pace.
#[test]
fn notes_once_what_holds_a_level_that_stops_opening_unready() {
  let Some(context) = create_test_context("to settle textures on") else {
    return;
  };
  let textures: TextureCache = TextureCache::new(&context.device, &context.queue, &create_workers());
  let mut load: SceneLoad = SceneLoad::new(Instant::now() - Duration::from_secs(31));
  let backlog: SceneBacklog = SceneBacklog {
    sectors: 1,
    ..SceneBacklog::default()
  };

  assert!(!load.is_opening(), "past its bound");
  assert!(!load.has_warned_timeout());

  load.advance(RenderStreamingProgress::default(), backlog, &[], &textures);
  assert!(load.has_warned_timeout(), "warned on its first frame past the timeout");
  assert!(!load.has_been_ready());
}

// Work that blocks a level soon after it was ready is reported as late, once a kind; past the span nothing is.
#[test]
fn audits_each_kind_of_hold_once_within_its_span_after_ready() {
  let mut audit: SceneAudit = SceneAudit::default();
  let second: Duration = Duration::from_secs(1);

  audit.audit(
    second,
    vec![SceneLoadBlocker::Skeletons(2), SceneLoadBlocker::Textures(5)],
  );
  audit.audit(
    second * 2,
    vec![
      SceneLoadBlocker::Textures(9),
      SceneLoadBlocker::Content(RenderContentKind::Grass),
    ],
  );

  assert_eq!(
    audit.list_late(),
    [
      SceneLoadBlocker::Skeletons(2),
      SceneLoadBlocker::Textures(5),
      SceneLoadBlocker::Content(RenderContentKind::Grass)
    ],
    "the first of each kind"
  );
  assert!(audit.is_auditing(second * 4));

  audit.audit(SceneAudit::SPAN, Vec::new());
  audit.audit(SceneAudit::SPAN, vec![SceneLoadBlocker::Structures(1)]);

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
  let mut load: SceneLoad = SceneLoad::new(Instant::now());
  let slot: u32 = textures.request("absent", TextureRole::Base, &source, &mut BTreeSet::new());
  let started: Instant = Instant::now();

  while textures.describe(&[slot], RenderTextureGroup::Surfaces)[0].state == RenderTextureState::Loading
    && started.elapsed() < Duration::from_secs(10)
  {
    update_textures(&mut textures, &context);
    std::thread::sleep(Duration::from_millis(5));
  }

  load.advance(
    RenderStreamingProgress::default(),
    SceneBacklog::default(),
    &[slot],
    &textures,
  );
  assert!(load.has_been_ready());
}

// A load that never settles gives its level back to its views before a host's loading view gives up.
#[test]
fn stops_opening_after_its_bound_though_never_ready() {
  let Some(made) = Instant::now().checked_sub(Duration::from_secs(31)) else {
    return;
  };

  assert!(!SceneLoad::new(made).is_opening());
  assert!(SceneLoad::new(Instant::now()).is_opening());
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
  let mut load: SceneLoad = SceneLoad::new(Instant::now());

  load.advance(
    RenderStreamingProgress {
      pending: vec![RenderContentKind::Lights],
      ..RenderStreamingProgress::default()
    },
    SceneBacklog::default(),
    &[],
    &textures,
  );
  assert!(!load.has_been_ready(), "its lights are still to come");

  load.advance(
    RenderStreamingProgress::default(),
    SceneBacklog::default(),
    &[],
    &textures,
  );
  assert!(load.has_been_ready());

  let later: u32 = textures.request("later", TextureRole::Base, &source, &mut BTreeSet::new());

  load.advance(
    RenderStreamingProgress::default(),
    SceneBacklog::default(),
    &[later],
    &textures,
  );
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
  let mut load: SceneLoad = SceneLoad::new(Instant::now());

  load.advance(
    RenderStreamingProgress {
      models: 120,
      models_total: 949,
      ..RenderStreamingProgress::default()
    },
    SceneBacklog::default(),
    &[],
    &textures,
  );

  let report: RenderLoadReport = load.describe(RenderSceneId(1), &[], &textures);

  assert_eq!((report.models, report.models_total), (120, 949));
}
