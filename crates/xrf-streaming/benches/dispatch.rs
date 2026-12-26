//! Cost the workers add to a level's worth of empty loads: queuing and running them by class and through nodes, queuing
//! them on a busy pool, and releasing them.

use std::hint::black_box;
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, Mutex};

use xrf_bench::{BatchSize, Criterion, Throughput, bench_main};
use xrf_job::testing::create_test_pool;
use xrf_streaming::{LoadHandle, LoadNode, LoadPrerequisite, LoadPriority, LoadWorkers};

/// Number of loads a large level queues at once: its sectors, models and textures.
const LOADS: usize = 1024;

/// Threads of the pool, few enough that a machine doing other work can run them all.
const WIDTH: usize = 4;

const CLASSES: [LoadPriority; 3] = [LoadPriority::Critical, LoadPriority::Normal, LoadPriority::Background];

fn create_workers() -> LoadWorkers {
  LoadWorkers::new(Arc::new(create_test_pool(WIDTH)))
}

/// Submits every load, one class after another, waits until the last ran and returns how many did.
fn submit_all(workers: &LoadWorkers) -> usize {
  let (ran, runs): (Sender<usize>, Receiver<usize>) = channel();

  for load in 0..LOADS {
    let ran: Sender<usize> = ran.clone();

    workers.submit(CLASSES[load % CLASSES.len()], move || {
      let _ = ran.send(load);
    });
  }

  drop(ran);
  runs.iter().count()
}

/// Launches one load, others that take it as an input and one that takes all of those, and returns the last value.
fn launch_graph(workers: &LoadWorkers) -> usize {
  let (told, answer): (Sender<usize>, Receiver<usize>) = channel();
  let source: LoadNode<usize> = workers.launch(LoadPriority::Critical, "source", &[], || 1);
  let parts: Vec<LoadNode<usize>> = (0..LOADS)
    .map(|_| {
      let read: LoadNode<usize> = source.clone();

      workers.launch(LoadPriority::Normal, "part", &[&source], move || {
        read.get().copied().unwrap_or_default()
      })
    })
    .collect();
  let read: Vec<LoadNode<usize>> = parts.clone();
  let inputs: [&dyn LoadPrerequisite; 1] = [&parts];
  let _: LoadNode<()> = workers.launch(LoadPriority::Normal, "whole", &inputs, move || {
    let _ = told.send(read.iter().filter_map(LoadNode::get).sum());
  });

  answer.recv().expect("the last load runs")
}

fn bench_loads(criterion: &mut Criterion) {
  let workers: LoadWorkers = create_workers();

  assert_eq!(submit_all(&workers), LOADS, "every load ran");
  assert_eq!(launch_graph(&workers), LOADS, "every part read its input");

  let mut group = criterion.benchmark_group("loads");

  group.throughput(Throughput::Elements(LOADS as u64));
  group.bench_function("submit", |bencher| {
    bencher.iter(|| black_box(submit_all(&workers)));
  });
  group.bench_function("launch", |bencher| {
    bencher.iter(|| black_box(launch_graph(&workers)));
  });
  group.finish();
}

/// Queued loads of one handle, and a channel end that closes once the last of them is dropped.
struct QueuedLevel {
  handle: Option<LoadHandle>,
  left: Receiver<()>,
}

impl QueuedLevel {
  fn queue(workers: &LoadWorkers) -> Self {
    let handle: LoadHandle = workers.create_handle();
    let level: LoadWorkers = workers.with_handle(&handle);
    let (held, left): (Sender<()>, Receiver<()>) = channel();

    for load in 0..LOADS {
      let held: Sender<()> = held.clone();

      level.submit(CLASSES[load % CLASSES.len()], move || {
        let _ = held.send(());
      });
    }

    Self {
      handle: Some(handle),
      left,
    }
  }

  /// Releases the loads, waits until the last is dropped and returns how many ran.
  fn release(&mut self) -> usize {
    drop(self.handle.take());
    self.left.iter().count()
  }
}

/// Waits for the loads to finish, so one measurement leaves the workers no work for the next.
impl Drop for QueuedLevel {
  fn drop(&mut self) {
    self.release();
  }
}

fn bench_handle(criterion: &mut Criterion) {
  let workers: LoadWorkers = create_workers();
  let (open, gate): (Sender<()>, Receiver<()>) = channel();
  let gate: Arc<Mutex<Receiver<()>>> = Arc::new(Mutex::new(gate));

  // Two rounds of blocked loads fill the pool, so the loads behind them stay queued until released.
  for _ in 0..WIDTH * 2 {
    let gate: Arc<Mutex<Receiver<()>>> = Arc::clone(&gate);

    workers.submit(LoadPriority::Critical, move || {
      let _ = gate.lock().expect("no load panics").recv();
    });
  }

  assert_eq!(
    QueuedLevel::queue(&workers).release(),
    0,
    "none of a released level's ran"
  );

  let mut group = criterion.benchmark_group("handle");

  group.throughput(Throughput::Elements(LOADS as u64));
  // Time a thread spends queuing loads while the pool is busy.
  group.bench_function("queue", |bencher| {
    bencher.iter_batched(
      || (),
      |()| QueuedLevel::queue(black_box(&workers)),
      BatchSize::PerIteration,
    );
  });
  group.bench_function("release", |bencher| {
    bencher.iter_batched_ref(
      || QueuedLevel::queue(&workers),
      |level| black_box(level.release()),
      BatchSize::PerIteration,
    );
  });
  group.finish();
  drop(open);
}

bench_main!(bench_loads, bench_handle);
