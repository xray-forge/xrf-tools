# xrf-streaming

Runs background loads on one shared worker pool, ordered by priority. The renderer, the world, the level presentation,
the editor, the CLI and the game all load through it.

| Type                 | Role                                                                                        |
| -------------------- | ------------------------------------------------------------------------------------------- |
| `LoadWorkers`        | The application's worker pool and its load queue; every loader holds a clone                |
| `LoadHandle`         | The owner's end of a set of loads, such as a level's: sets their priority, releases on drop |
| `StreamingPriority`  | How soon a handle's loads run against other handles': `Highest` to `Lowest`                 |
| `LoadPriority`       | A load's class within its handle: `Critical`, `Normal`, `Background`                        |
| `LoadNode`           | A launched load's result, which later loads take as an input                                |
| `LoadPrerequisite`   | Anything a load can wait on: a node, or a list of nodes settled together                    |
| `StagingBudget`      | The bytes all loads may hold staged for the GPU at once                                     |
| `StagingReservation` | Bytes one load holds against the budget, returned on drop                                   |
| `LoaderReceiver`     | A `Sync` receiving end of a loader's channel; `take_answer` takes a one-shot answer         |

A load that reads other loads names them at launch. It is queued only once they settle, so no load waits for another
inside the pool:

```rust
use std::sync::Arc;

use xrf_job::testing::create_test_pool;
use xrf_streaming::{LoadNode, LoadPriority, LoadWorkers};

let workers: LoadWorkers = LoadWorkers::new(Arc::new(create_test_pool(2)));
let sizes: LoadNode<Vec<u32>> = workers.launch(LoadPriority::Critical, "sizes", &[], || vec![3, 1, 2]);
let read: LoadNode<Vec<u32>> = sizes.clone();
let total: LoadNode<u32> = workers.launch(LoadPriority::Normal, "total", &[&sizes], move || {
  read.get().map_or(0, |sizes| sizes.iter().sum())
});

while total.is_pending() {
  std::thread::yield_now();
}

assert_eq!(total.get(), Some(&6));
```

The pool comes from the `xrf_job` execution plan; this crate creates none.

## Ordering

Loads run by handle priority, then by class, then in submission order. The queue re-sorts only when a handle's priority
changes or a handle is released.

- `LoadWorkers::create_handle` makes a handle inside the workers' current one. It follows the parent's priority until
  it sets its own, and is released with it.
- Loads under no handle run at `Highest`, the priority of a shown level, and are never released.
- A level's loads, the renderer's included, go under that level's handle.

A dispatcher thread outside the pool hands loads over, with at most two rounds of the pool's width in flight. A job
spawned from a pool thread would go to that thread's own queue, ahead of everything queued from outside, and hold other
work back. Other work on the pool therefore waits behind two rounds of loads at most.

## Release

Dropping a `LoadHandle` releases its loads:

- Submitted loads (`LoadWorkers::submit`) are dropped unrun, whether still queued or handed to the pool but not started.
- Launched loads (`LoadWorkers::launch`) still run, at `Lowest`, because other handles' loads may read their nodes.
- Nothing is dropped under the queue lock, since dropping a load can queue another.

Loads still queued when the last `LoadWorkers` clone drops never run.

## Nodes

A `LoadNode` settles once: with the load's result, or with nothing when the load never ran or ended without answering.
Loads that take it as an input run either way and read what it holds.

`LoadWorkers::after` runs a continuation when its prerequisites settle, inside the load that settled the last one. It
may only queue loads, never read or wait.

## GPU staging

`LoadWorkers::launch_staged` launches a load that stages data for the GPU. The budget is 256 MiB by default
(`LoadWorkers::STAGING_BUDGET`, `LoadWorkers::with_staging_budget` to change it).

1. The load reserves its staging buffer bytes with `StagingBudget::reserve`.
2. Whoever records the buffer copies drops the `StagingReservation`.
3. While reserved bytes reach the budget, staging loads stay queued and other loads run.

A load's size is known only after it stages, so the peak can exceed the budget by the staging loads in flight.

## Checks

Run `cargo test --locked -p xrf-streaming`; `cargo bench -p xrf-streaming --bench dispatch` times queueing, running and
releasing a level's loads.
