//! What a scene's store costs without a GPU, over 8192 records of a static row's size.
//!
//! - **Change.** 512 records changed through their handles and what changed listed for the mirror, as a frame of moving
//!   objects does.
//! - **Churn.** 512 records taken out and others put in, then what changed listed.

use std::hint::black_box;
use std::time::Duration;

use criterion::{Criterion, criterion_group, criterion_main};
use xrf_renderer_core::{ProxyHandle, ProxyStore};

type Record = [u32; 4];

/// Records held, and how many a round changes or replaces.
const HELD: usize = 8192;
const TOUCHED: usize = 512;

fn filled() -> (ProxyStore<Record>, Vec<ProxyHandle<Record>>) {
  let mut store: ProxyStore<Record> = ProxyStore::new();
  let handles: Vec<ProxyHandle<Record>> = (0..HELD).map(|index| store.add([index as u32; 4])).collect();

  store.take_changed();

  (store, handles)
}

/// Changes records spread over the store and lists what changed.
fn change(store: &mut ProxyStore<Record>, handles: &[ProxyHandle<Record>], round: usize) -> Vec<u32> {
  for index in 0..TOUCHED {
    if let Some(record) = store.get_mut(handles[(index * 131 + round) % handles.len()]) {
      record[0] = record[0].wrapping_add(1);
    }
  }

  store.take_changed()
}

/// Takes records spread over the store out, puts others in, and lists what changed.
fn churn(store: &mut ProxyStore<Record>, handles: &mut [ProxyHandle<Record>], round: usize) -> Vec<u32> {
  for index in 0..TOUCHED {
    let held: &mut ProxyHandle<Record> = &mut handles[(index * 131 + round) % HELD];

    store.remove(*held);
    *held = store.add([index as u32; 4]);
  }

  store.take_changed()
}

fn bench_store(criterion: &mut Criterion) {
  let (mut store, mut handles): (ProxyStore<Record>, Vec<ProxyHandle<Record>>) = filled();

  assert_eq!(
    change(&mut store, &handles, 0).len(),
    TOUCHED,
    "each record changed is listed once"
  );
  assert!(
    churn(&mut store, &mut handles, 0).len() > TOUCHED / 2 && store.len() == HELD,
    "records come as others go"
  );

  let mut group = criterion.benchmark_group("store");
  let mut round: usize = 0;

  group.bench_function("change", |bencher| {
    bencher.iter(|| {
      round += 1;
      black_box(change(&mut store, &handles, round))
    });
  });
  group.bench_function("churn", |bencher| {
    bencher.iter(|| {
      round += 1;
      black_box(churn(&mut store, &mut handles, round))
    });
  });
  group.finish();
}

fn configure() -> Criterion {
  Criterion::default()
    .warm_up_time(Duration::from_secs(1))
    .measurement_time(Duration::from_secs(3))
}

criterion_group! {
  name = benches;
  config = configure();
  targets = bench_store
}
criterion_main!(benches);
