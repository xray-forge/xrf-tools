//! The sectors a level packs on the workers: a pool's width at a time, the next started when the finished are taken.

use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender, channel};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

use xrf_renderer_contract::RenderWorkers;

use xrf_visual::SectorMeasure;

use crate::host::world_level_source::WorldLevelSource;
use crate::level::loading::level_loader::LevelLoader;
use crate::level::loading::sector_intake::SectorIntake;
use crate::level::loading::sector_load::SectorLoad;
use crate::tests::fixtures::TestLevelSource;
use crate::tests::test_workers::create_workers;

/// Longer than any of these waits should take, so a broken bound fails rather than hangs.
const WAIT: Duration = Duration::from_secs(10);

/// A level of `sectors` sectors, each packing into nothing once `gate` lets it (at once where none is given), counting
/// how many were packed.
fn counted_source(sectors: u32, gate: Option<Receiver<()>>) -> (Arc<dyn WorldLevelSource>, Arc<AtomicU32>) {
  let packed: Arc<AtomicU32> = Arc::new(AtomicU32::new(0));
  let counter: Arc<AtomicU32> = Arc::clone(&packed);
  let gate: Mutex<Option<Receiver<()>>> = Mutex::new(gate);
  let source: Arc<dyn WorldLevelSource> = Arc::new(TestLevelSource {
    sectors,
    pack: Box::new(move |_| {
      if let Some(gate) = gate.lock().unwrap_or_else(PoisonError::into_inner).as_ref() {
        let _ = gate.recv_timeout(WAIT);
      }

      counter.fetch_add(1, Ordering::AcqRel);

      Err(TestLevelSource::none())
    }),
    ..TestLevelSource::default()
  });

  (source, packed)
}

// Work queued on the pool after the loader started runs once its first rounds of sectors are packed, not after the
// level: no more of them than `ROUNDS_IN_FLIGHT` of the pool's width wait ahead of it.
#[test]
fn queues_no_more_sectors_than_its_rounds_of_the_pool_ahead_of_other_work() {
  let workers: RenderWorkers = create_workers();
  let bound: u32 = workers.get_width() as u32 * LevelLoader::ROUNDS_IN_FLIGHT;
  let (open, gate): (Sender<()>, Receiver<()>) = channel();
  let (source, packed) = counted_source(bound * 2, Some(gate));
  let mut loader: LevelLoader = LevelLoader::start(source, &workers);

  // Packing starts once the measures are in, which a take finds; the gate holds every sector meanwhile.
  for _ in 0..20 {
    loader.take();
    std::thread::sleep(Duration::from_millis(1));
  }

  let (seen, packed_before): (Sender<u32>, Receiver<u32>) = channel();
  let counter: Arc<AtomicU32> = Arc::clone(&packed);

  workers.spawn(move || {
    let _ = seen.send(counter.load(Ordering::Acquire));
  });
  drop(open);

  let before: u32 = packed_before
    .recv_timeout(WAIT)
    .expect("the work queued after the loader runs");

  assert!(before <= bound, "{before} sectors packed first");
}

#[test]
fn packs_every_sector_once_as_they_are_taken() {
  let (source, packed) = counted_source(10, None);
  let mut loader: LevelLoader = LevelLoader::start(source, &create_workers());
  let mut taken: Vec<SectorLoad> = Vec::new();
  let started: Instant = Instant::now();

  while taken.len() < 10 && started.elapsed() < WAIT {
    taken.extend(loader.take().loads);
    std::thread::sleep(Duration::from_millis(1));
  }

  let mut sectors: Vec<u32> = taken.iter().map(|load| load.sector).collect();

  sectors.sort_unstable();

  assert_eq!(sectors, (0..10).collect::<Vec<u32>>());
  assert_eq!(packed.load(Ordering::Acquire), 10);
}

/// What taking every sector of a 10-sector level handed over: the measures, the sectors, and the sectors that came
/// while no measure had come yet.
fn take_all(source: TestLevelSource) -> [usize; 3] {
  let mut loader: LevelLoader = LevelLoader::start(Arc::new(source), &create_workers());
  let [mut measures, mut taken, mut unmeasured]: [usize; 3] = [0; 3];
  let started: Instant = Instant::now();

  while taken < 10 && started.elapsed() < WAIT {
    let intake: SectorIntake = loader.take();

    measures += usize::from(intake.measure.is_some());
    unmeasured += if measures == 0 { intake.loads.len() } else { 0 };
    taken += intake.loads.len();
    std::thread::sleep(Duration::from_millis(1));
  }

  [measures, taken, unmeasured]
}

// The scene sizes its geometry by the measure before it takes in a sector, so no sector comes ahead of it.
#[test]
fn hands_over_the_sectors_measure_once_before_any_sector() {
  let source: TestLevelSource = TestLevelSource {
    sectors: 10,
    pack: Box::new(|_| Err(TestLevelSource::none())),
    measure: Some(vec![
      SectorMeasure {
        baked_vertices: 1,
        ..SectorMeasure::default()
      };
      10
    ]),
    ..TestLevelSource::default()
  };

  assert_eq!(take_all(source), [1, 10, 0]);
}

// A source that cannot measure its sectors hands none over, and its sectors still come.
#[test]
fn hands_over_the_sectors_of_a_source_without_a_measure() {
  let source: TestLevelSource = TestLevelSource {
    sectors: 10,
    pack: Box::new(|_| Err(TestLevelSource::none())),
    ..TestLevelSource::default()
  };

  assert_eq!(take_all(source), [0, 10, 10]);
}

#[test]
fn tells_the_source_once_that_its_last_sector_was_packed() {
  let packed: Arc<AtomicU32> = Arc::new(AtomicU32::new(0));
  let counter: Arc<AtomicU32> = Arc::clone(&packed);
  let (finish, finishes): (Sender<u32>, Receiver<u32>) = channel();
  let source: Arc<dyn WorldLevelSource> = Arc::new(TestLevelSource {
    sectors: 10,
    pack: Box::new(move |sector| {
      // The later sectors of a round end first, so the last to finish is not the last started.
      std::thread::sleep(Duration::from_millis(u64::from(10 - sector)));
      counter.fetch_add(1, Ordering::AcqRel);

      Err(TestLevelSource::none())
    }),
    finish_packing: Box::new(move || {
      let _ = finish.send(packed.load(Ordering::Acquire));
    }),
    ..TestLevelSource::default()
  });
  let mut loader: LevelLoader = LevelLoader::start(source, &create_workers());
  let mut taken: usize = 0;
  let started: Instant = Instant::now();

  while taken < 10 && started.elapsed() < WAIT {
    taken += loader.take().loads.len();
    std::thread::sleep(Duration::from_millis(1));
  }

  assert_eq!(finishes.recv_timeout(WAIT), Ok(10), "every sector was packed before");

  // The source, and the sender with it, goes with the loader and the jobs still ending.
  drop(loader);

  assert_eq!(
    finishes.recv_timeout(WAIT),
    Err(RecvTimeoutError::Disconnected),
    "it is told once"
  );
}

#[test]
fn opens_a_level_of_no_sectors() {
  let (source, packed) = counted_source(0, None);
  let mut loader: LevelLoader = LevelLoader::start(source, &create_workers());

  assert_eq!(loader.get_total(), 0);
  assert!(loader.take().loads.is_empty());
  assert_eq!(packed.load(Ordering::Acquire), 0);
}

// The largest sectors pack first, so none is left to end the load; sectors alike, or a source that cannot measure them,
// keep their own order.
#[test]
fn orders_the_sectors_largest_first_by_their_measures() {
  let measure = |vertices: u64, indices: u64| SectorMeasure {
    baked_vertices: vertices,
    indices,
    ..SectorMeasure::default()
  };
  let measures: [SectorMeasure; 4] = [measure(10, 0), measure(5, 40), measure(10, 0), measure(1, 1)];

  assert_eq!(LevelLoader::order(4, Some(&measures)), [1, 0, 2, 3]);
  assert_eq!(LevelLoader::order(4, None), [0, 1, 2, 3]);
}
