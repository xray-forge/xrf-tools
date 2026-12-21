# xrf-streaming

How the tools load in the background: one worker pool shared by every loader, one queue that hands loads to it by
priority, handles that set how soon a set of loads runs and release them, and loads that wait on other loads without
holding a worker. The renderer, the world, the level presentation, the editor, the CLI and the game all load through
it.

**Start here.**

| Type                | Is                                                                                                                                                                   |
| ------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `LoadWorkers`       | The application's worker pool and its load queue; cloned by every loader                                                                                             |
| `LoadHandle`        | The owner's end of a set of loads, a level's or a loader's: their priority, released on drop                                                                         |
| `StreamingPriority` | How soon a handle's loads run against other handles', Highest to Lowest                                                                                              |
| `LoadPriority`      | The class a load is queued by within its handle: critical reads, what a level shows, rechecks                                                                        |
| `LoadNode`          | A launched load: what it read once it settles, which later loads take as an input                                                                                    |
| `LoadPrerequisite`  | Anything a load can wait on: a node, or a list of nodes settled together                                                                                             |
| `StagingBudget`     | The bytes the workers' loads may hold staged for the GPU at once, which a load that stages reserves from                                                             |
| `LoaderReceiver`    | The receiving end of a loader's channel, `Sync` so state shared by a frame's passes can hold it; `LoaderReceiver::take_answer` takes a one-shot loader's answer once |

A load that reads others names them when it is launched, and is queued only once they settled, so no load waits for
another inside the pool:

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

## Rules

- **The queue hands loads to the pool from its own thread.** A job a pool worker spawns goes to that worker's own
  queue, ahead of everything queued from outside, so loads that queued their followers from inside would hold every
  other job back. At most two rounds of the pool's width are in flight, so other work on the pool waits behind two
  rounds of loads at most.
- **Loads run by their handle's priority, then their class, then the order they came in.** The queue keys them again
  only when a handle's priority changed or a handle was released. A handle made from scoped workers sits within theirs,
  following its priority until it sets its own. Loads under no handle run at the highest, as a level shown does; a
  level's own loads, the renderer's among them, go under its handle. A released handle's launched loads run at the
  lowest.
- **A released handle drops its submitted loads unrun**, those still queued and those handed to the pool but not
  started, as a level or a loader let go of stops costing work. Its launched loads run, since another handle's loads
  may read their nodes. Nothing is dropped under the queue's lock: dropping a load can queue another.
- **Loads that stage for the GPU wait for room** (`LoadWorkers::launch_staged`, 256 MiB by default): a load that stages
  reserves its staging buffers' bytes (`StagingBudget::reserve`), and whoever records their copies drops the
  `StagingReservation`. While the bytes reserved reach the budget, staging loads stay queued and the rest run. A load's
  bytes are known only once it staged, so the peak passes the budget by at most the staging loads in flight.
- **A node settles once**, with what its load read, or with nothing where the load never ran (the workers went first)
  or ended without answering. Loads that take it as an input run either way and read what it holds.
- **A continuation only queues.** What runs as a node settles (`LoadWorkers::after`) runs inside the load that settled
  it, so it must not read or wait.
- The pool comes from `xrf_job`'s execution plan; this crate builds none.
