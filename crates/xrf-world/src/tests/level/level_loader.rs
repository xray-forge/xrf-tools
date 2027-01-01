//! Packing of a level's sectors on the workers: queued once sizes are read, largest first, handed over when packed.

use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender, channel};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

use xrf_collections::HashMap;
use xrf_job::testing::create_test_pool;
use xrf_renderer_contract::StaticSectorSize;
use xrf_streaming::{LoadHandle, LoadNode, LoadPriority, LoadWorkers};

use crate::host::world_level_read::WorldLevelRead;
use crate::host::world_level_source::WorldLevelSource;
use crate::level::loading::level_loader::LevelLoader;
use crate::level::loading::loaded_sectors::LoadedSectors;
use crate::level::loading::sector_load::SectorLoad;
use crate::level::loading::sector_packing::SectorPacking;
use crate::tests::fixtures::TestLevelSource;
use crate::tests::test_workers::create_workers;

const WAIT: Duration = Duration::from_secs(10);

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

#[test]
fn packs_every_sector_once_as_they_are_taken() {
  let (source, packed) = counted_source(10, None);
  let workers: LoadWorkers = create_workers();
  let mut loader: LevelLoader = LevelLoader::start(source, &workers);
  let mut taken: Vec<SectorLoad> = Vec::new();
  let started: Instant = Instant::now();

  while taken.len() < 10 && started.elapsed() < WAIT {
    taken.extend(loader.poll().loads);
    std::thread::sleep(Duration::from_millis(1));
  }

  let mut sectors: Vec<u32> = taken.iter().map(|load| load.sector).collect();

  sectors.sort_unstable();

  assert_eq!(sectors, (0..10).collect::<Vec<u32>>());
  assert_eq!(packed.load(Ordering::Acquire), 10);
}

/// Returns the counts of sizes, of sectors, and of sectors that arrived before the size, for a 10-sector level.
fn take_all(source: TestLevelSource) -> [usize; 3] {
  let workers: LoadWorkers = create_workers();
  let mut loader: LevelLoader = LevelLoader::start(Arc::new(source), &workers);
  let [mut sizes, mut taken, mut early]: [usize; 3] = [0; 3];
  let started: Instant = Instant::now();

  while taken < 10 && started.elapsed() < WAIT {
    let loaded: LoadedSectors = loader.poll();

    sizes += usize::from(loaded.size.is_some());
    early += if sizes == 0 { loaded.loads.len() } else { 0 };
    taken += loaded.loads.len();
    std::thread::sleep(Duration::from_millis(1));
  }

  [sizes, taken, early]
}

// The scene sizes its geometry before it takes in a sector.
#[test]
fn hands_over_the_sectors_size_once_before_any_sector() {
  let source: TestLevelSource = TestLevelSource {
    sectors: 10,
    pack: Box::new(|_| Err(TestLevelSource::none())),
    size: Some(vec![
      StaticSectorSize {
        baked_vertices: 1,
        ..StaticSectorSize::default()
      };
      10
    ]),
    ..TestLevelSource::default()
  };

  assert_eq!(take_all(source), [1, 10, 0]);
}

#[test]
fn hands_over_the_sectors_of_a_source_without_sizes() {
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
      // Later sectors of a round end first, so the last to finish is not the last started.
      std::thread::sleep(Duration::from_millis(u64::from(10 - sector)));
      counter.fetch_add(1, Ordering::AcqRel);

      Err(TestLevelSource::none())
    }),
    finish_packing: Box::new(move || {
      let _ = finish.send(packed.load(Ordering::Acquire));
    }),
    ..TestLevelSource::default()
  });
  let workers: LoadWorkers = create_workers();
  let mut loader: LevelLoader = LevelLoader::start(source, &workers);
  let mut taken: usize = 0;
  let started: Instant = Instant::now();

  while taken < 10 && started.elapsed() < WAIT {
    taken += loader.poll().loads.len();
    std::thread::sleep(Duration::from_millis(1));
  }

  assert_eq!(finishes.recv_timeout(WAIT), Ok(10), "every sector was packed before");

  // The source and its sender are dropped with the loader and the last running jobs.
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
  let workers: LoadWorkers = create_workers();
  let mut loader: LevelLoader = LevelLoader::start(source, &workers);

  assert_eq!(loader.get_total(), 0);
  assert!(loader.poll().loads.is_empty());
  assert_eq!(packed.load(Ordering::Acquire), 0);
}

// Equal sectors, and sectors without sizes, keep their own order.
#[test]
fn orders_the_sectors_largest_first_by_their_sizes() {
  let size = |vertices: u64, indices: u64| StaticSectorSize {
    baked_vertices: vertices,
    indices,
    ..StaticSectorSize::default()
  };
  let sizes: [StaticSectorSize; 4] = [size(10, 0), size(5, 40), size(10, 0), size(1, 1)];

  assert_eq!(LevelLoader::list_load_order(4, Some(&sizes)), [1, 0, 2, 3]);
  assert_eq!(LevelLoader::list_load_order(4, None), [0, 1, 2, 3]);
}

// Sectors queued after the handle was released are dropped without running.
#[test]
fn packs_no_sector_of_a_level_whose_handle_was_released() {
  let (source, packed) = counted_source(10, None);
  let (sender, _receiver): (Sender<SectorLoad>, Receiver<SectorLoad>) = channel();
  let finished: Arc<AtomicU32> = Arc::new(AtomicU32::new(0));
  let packing: SectorPacking = SectorPacking {
    source,
    sender,
    total: 10,
    finished: Arc::clone(&finished),
  };
  // One worker runs loads in queue order, so the probe ends after any sector queued before it.
  let workers: LoadWorkers = LoadWorkers::new(Arc::new(create_test_pool(1)));
  let handle: LoadHandle = workers.create_handle();
  let level: LoadWorkers = workers.with_handle(&handle);
  let (probe, probed): (Sender<()>, Receiver<()>) = channel();

  drop(handle);
  packing.submit(&level, &(0..10).collect::<Vec<u32>>());
  workers.submit(LoadPriority::Normal, move || {
    let _ = probe.send(());
  });

  assert_eq!(probed.recv_timeout(WAIT), Ok(()));
  assert_eq!(finished.load(Ordering::Acquire), 0);
  assert_eq!(packed.load(Ordering::Acquire), 0);
}

#[test]
fn packs_no_sector_before_the_inputs_its_source_names() {
  let (open, gate): (Sender<()>, Receiver<()>) = channel();
  let gate: Mutex<Receiver<()>> = Mutex::new(gate);
  let workers: LoadWorkers = create_workers();
  let geometry: LoadNode<()> = workers.launch(LoadPriority::Critical, "geometry", &[], move || {
    let _ = gate.lock().unwrap_or_else(PoisonError::into_inner).recv_timeout(WAIT);
  });
  let (source, packed) = counted_source(4, None);
  let mut inputs: HashMap<WorldLevelRead, Vec<LoadNode<()>>> = HashMap::new();

  inputs.insert(WorldLevelRead::Sectors, vec![geometry]);

  let source: Arc<dyn WorldLevelSource> = Arc::new(TestLevelSource {
    sectors: 4,
    pack: Box::new(move |sector| source.pack_sector(sector)),
    inputs,
    ..TestLevelSource::default()
  });
  let mut loader: LevelLoader = LevelLoader::start(source, &workers);

  std::thread::sleep(Duration::from_millis(50));

  assert!(loader.poll().loads.is_empty());
  assert_eq!(packed.load(Ordering::Acquire), 0);

  let _ = open.send(());
  let started: Instant = Instant::now();

  while packed.load(Ordering::Acquire) < 4 && started.elapsed() < WAIT {
    std::thread::sleep(Duration::from_millis(1));
  }

  assert_eq!(packed.load(Ordering::Acquire), 4);
}
