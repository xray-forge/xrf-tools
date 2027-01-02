//! Streaming of a level into its scene: failures are counted once, and a level dropped mid-load leaves nothing behind.

use std::sync::Arc;
use std::sync::atomic::Ordering;
use std::sync::mpsc::{Receiver, Sender, channel};
use std::time::{Duration, Instant};

use xrf_collections::HashMap;
use xrf_renderer_contract::{RenderContentKind, RenderSceneFrame, RenderSceneId, RenderViewportId, RenderWorld};
use xrf_streaming::{LoadNode, LoadPriority, LoadWorkers};

use crate::host::spawn::world_level_spawn::WorldLevelSpawn;
use crate::host::world_level_read::WorldLevelRead;
use crate::tests::fixtures::{SilentSink, TestLevelReads, TestLevelSource};
use crate::tests::test_workers::create_workers;
use crate::world::World;

const WAIT: Duration = Duration::from_secs(10);

fn advance_until(world: &mut World, until: impl Fn(&RenderSceneFrame) -> bool) -> Option<RenderSceneFrame> {
  let started: Instant = Instant::now();

  while started.elapsed() < WAIT {
    let frames: HashMap<RenderSceneId, RenderSceneFrame> = world.advance_scenes(Instant::now(), HashMap::new());

    if let Some(frame) = frames.into_values().find(|frame| until(frame)) {
      return Some(frame);
    }

    std::thread::sleep(Duration::from_millis(2));
  }

  None
}

#[test]
fn finishes_streaming_a_level_whose_sectors_all_fail_counting_each_once() {
  let mut world: World = World::new(create_workers());
  let viewport: RenderViewportId = RenderViewportId(1);

  world.attach(viewport, Box::new(SilentSink));

  // The fixture packs no sector, so all three fail.
  world.show_level(
    viewport,
    Some(Arc::new(TestLevelSource {
      sectors: 3,
      ..TestLevelSource::default()
    })),
  );

  let done: RenderSceneFrame = advance_until(&mut world, |frame| {
    !frame.streaming.pending.contains(&RenderContentKind::Sectors)
  })
  .expect("the sectors done");

  assert_eq!((done.streaming.sectors, done.streaming.sectors_total), (0, 3));

  for _ in 0..8 {
    world.advance_scenes(Instant::now(), HashMap::new());
  }

  assert_eq!(world.describe_findings(viewport).sectors.len(), 3);
}

// A kind missing from the first frame's list would let the scene count as ready without it.
#[test]
fn lists_everything_a_level_loads_as_pending_before_any_of_it_is_read() {
  let workers: LoadWorkers = create_workers();
  let (open, held): (Sender<()>, Receiver<()>) = channel();
  let gate: LoadNode<()> = workers.launch(LoadPriority::Critical, "a held read", &[], move || {
    let _ = held.recv();
  });
  let mut world: World = World::new(workers);
  let viewport: RenderViewportId = RenderViewportId(1);

  world.attach(viewport, Box::new(SilentSink));
  world.show_level(
    viewport,
    Some(Arc::new(TestLevelSource {
      sectors: 1,
      inputs: WorldLevelRead::ALL
        .into_iter()
        .map(|read| (read, vec![gate.clone()]))
        .collect(),
      ..TestLevelSource::default()
    })),
  );

  let first: RenderSceneFrame = world
    .advance_scenes(Instant::now(), HashMap::new())
    .into_values()
    .next()
    .expect("the level's first frame");

  for kind in [
    RenderContentKind::Sectors,
    RenderContentKind::Objects,
    RenderContentKind::Lights,
    RenderContentKind::Particles,
    RenderContentKind::Grass,
  ] {
    assert!(first.streaming.pending.contains(&kind), "{kind:?}");
  }

  open.send(()).expect("the gate still waits");
  advance_until(&mut world, |frame| frame.streaming.pending.is_empty()).expect("nothing left to read");
}

#[test]
fn leaves_no_scene_behind_a_level_let_go_while_it_streams() {
  let mut world: World = World::new(create_workers());
  let viewport: RenderViewportId = RenderViewportId(1);

  world.attach(viewport, Box::new(SilentSink));

  world.show_level(
    viewport,
    Some(Arc::new(TestLevelSource {
      sectors: 64,
      ..TestLevelSource::default()
    })),
  );
  world.advance_scenes(Instant::now(), HashMap::new());
  world.show_level(viewport, None);

  for _ in 0..8 {
    assert!(world.advance_scenes(Instant::now(), HashMap::new()).is_empty());
    std::thread::sleep(Duration::from_millis(2));
  }
}

fn create_spawn(count: usize) -> WorldLevelSpawn {
  WorldLevelSpawn {
    visuals: (0..count).map(|index| format!("visual_{index}")).collect(),
    objects: Vec::new(),
    detail: 0.0,
  }
}

fn list_model_counts(source: TestLevelSource) -> Vec<(u32, u32)> {
  let mut world: World = World::new(create_workers());
  let viewport: RenderViewportId = RenderViewportId(1);
  let mut counts: Vec<(u32, u32)> = Vec::new();

  world.attach(viewport, Box::new(SilentSink));
  world.show_level(
    viewport,
    Some(Arc::new(TestLevelSource {
      spawn: Some(create_spawn(40)),
      ..source
    })),
  );

  let started: Instant = Instant::now();

  while started.elapsed() < WAIT {
    for frame in world.advance_scenes(Instant::now(), HashMap::new()).into_values() {
      counts.push((frame.streaming.models, frame.streaming.models_total));

      if !frame.streaming.pending.contains(&RenderContentKind::Objects) {
        counts.dedup();

        return counts;
      }
    }

    std::thread::sleep(Duration::from_millis(2));
  }

  panic!("the spawn is never done: {counts:?}");
}

// A failed visual counts too, so the count always reaches the total.
#[test]
fn counts_the_models_read_up_to_the_spawn_s_visuals_whatever_failed() {
  let held: Vec<String> = create_spawn(30).visuals;

  for (name, source) in [
    (
      "ten of them missing",
      TestLevelSource {
        visuals: held,
        ..TestLevelSource::default()
      },
    ),
    (
      "every batch failing",
      TestLevelSource {
        is_models_failing: true,
        ..TestLevelSource::default()
      },
    ),
  ] {
    let counts: Vec<(u32, u32)> = list_model_counts(source);

    assert!(counts.is_sorted(), "{name}: {counts:?}");
    assert_eq!(counts.last(), Some(&(40, 40)), "{name}");
    assert!(
      counts.iter().all(|(_, total)| *total == 0 || *total == 40),
      "{name}: {counts:?}"
    );
  }
}

#[test]
fn reads_no_further_models_of_a_level_let_go_while_it_streams() {
  let mut world: World = World::new(create_workers());
  let viewport: RenderViewportId = RenderViewportId(1);
  let reads: Arc<TestLevelReads> = Arc::default();

  world.attach(viewport, Box::new(SilentSink));
  // Ten batches, of which the two test workers read two at once.
  world.show_level(
    viewport,
    Some(Arc::new(TestLevelSource {
      spawn: Some(create_spawn(160)),
      models_delay: Duration::from_millis(40),
      reads: Arc::clone(&reads),
      ..TestLevelSource::default()
    })),
  );
  advance_until(&mut world, |_| reads.models.load(Ordering::SeqCst) > 0).expect("a batch is being read");
  world.show_level(viewport, None);

  let closed: Instant = Instant::now();

  // Keep drawing for longer than the ten batches would take.
  while closed.elapsed() < Duration::from_millis(400) {
    world.advance_scenes(Instant::now(), HashMap::new());
    std::thread::sleep(Duration::from_millis(2));
  }

  assert!(reads.models.load(Ordering::SeqCst) <= 2);
}
