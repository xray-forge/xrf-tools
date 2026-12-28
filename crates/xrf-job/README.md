# xrf-job

Progress reporting, cooperative cancellation and worker limits for long-running XRF operations, plus thread placement,
priority and heartbeats.

An operation takes a `JobHandle`, usually in its options struct, and runs on an installed thread pool. The CLI and the
editor decide where progress goes, when to cancel, and how many workers to use. Live messages belong to
[xrf-output](../xrf-output/README.md), and final findings to [xrf-report](../xrf-report/README.md).

## Report progress

A `JobHandle` is one run's progress and cancellation. Clones share the run: the editor moves one clone to the thread
doing the work and calls `cancel` on another.

| Constructor                       | Use                                                                               |
| --------------------------------- | --------------------------------------------------------------------------------- |
| `JobHandle::inert()` or `default` | Reports nowhere but can still be cancelled; most tests use it                     |
| `JobHandle::new(sink)`            | Reports to a `ProgressSink` at most once per `DEFAULT_PROGRESS_INTERVAL` (100 ms) |
| `JobHandle::with_interval(..)`    | The same with another interval; `Duration::ZERO` reports every unit, for tests    |

The operation enters scopes, counts work, and checks for cancellation between units:

```rust
use xrf_job::{JobHandle, JobScope};

# fn entries() -> Vec<u32> { vec![1, 2, 3] }
# fn write_entry(_: u32) {}
# fn main() -> xrf_error::XrfResult {
let job: JobHandle = JobHandle::inert();
let writing: JobScope = job.enter("write", Some(entries().len() as u64));

for entry in entries() {
  // Between entries, never inside one: a write already started cannot be halved.
  job.check_cancelled()?;

  write_entry(entry);
  writing.advance();
}
# Ok(())
# }
```

- `enter(id, total)` returns a `JobScope`, which leaves the scope when dropped. Pass `None` for an unknown total.
  `enter_bytes` counts bytes instead of items.
- A scope counts with `advance` or `advance_by(units)` and nests with its own `enter`. All workers of a pool can advance
  one scope. Leaving a child adds nothing to its parent's count.
- The active scopes are a stack, so they show nesting, not siblings. Work running beside other work in one job uses
  `without_progress`, a handle with the same cancellation and clock whose scopes reach no sink.
- Entering and leaving a scope report at once; `advance` reports only when the interval has passed. `report_if_due` lets
  a phase with nothing to count report too.
- `set_detail` names what a sequential job is working on; leave it empty for parallel work.

Each `JobProgress` snapshot carries the active scopes, the time since the handle was created, and the current detail.
`NoopSink` discards snapshots and `RecordingSink` keeps them for tests; the CLI and the editor have their own sinks. A
sink is called from any thread, and blocking in it blocks that worker.

## Record spans

A span is a named, timed part of a job's work. `in_span(name, work)` runs `work` inside a profiler zone on the current
thread, then records a `JobSpan` with its `start` and `duration`. Use one span per phase a report names, never one per
unit.

- A handle, its clones and its `without_progress` handles share one record, from any thread.
- `recording_spans` returns a handle of the same run with a separate record, so a step's report holds only its own
  spans. `take_spans` empties the record and returns the spans in start order, an outer span before its inner ones.
- Scopes are not timed: a `JobScope` may be left on another thread, where a profiler zone cannot end.

## Cancel

Cancellation is cooperative; nothing is interrupted or rolled back. `cancel` sets a flag, `is_cancelled` reads it, and
`check_cancelled` returns `XrfError::Cancelled`, so a loop or a parallel `try_for_each` stops with `?`.

The operation catches its own `Cancelled` and returns its normal result with `outcome` set to `JobOutcome::Cancelled`,
so the caller still learns which files were written. Its counts describe the work done before the stop.

## Limit workers

`ExecutionRequest` is parsed from `auto` (any case), a worker count from 1 to `ExecutionRequest::MAX_WORKERS` (1024), or
a share of the host from `1%` to `100%`. Anything else is `XrfError::Invalid`.

`resolve` turns it into an `ExecutionPlan`. `auto` takes every processor the process may run on, following its affinity
on Windows too; a share rounds down, to at least one worker.

```rust
use std::str::FromStr;

use xrf_job::{ExecutionOrigin, ExecutionPlan, ExecutionRequest};

# fn main() -> xrf_error::XrfResult {
let requested: ExecutionRequest = ExecutionRequest::from_str("50%")?;
let plan: ExecutionPlan = requested.resolve();

assert!(plan.get_workers().get() >= 1);
assert_eq!(plan.get_origin(), ExecutionOrigin::Requested);
# Ok(())
# }
```

The plan's worker count is a ceiling for the whole operation.

- A binary runs one operation in `plan.install(..)`, or keeps one pool from `plan.build_pool()` and installs every
  operation into it. Nested Rayon work, including a dependency's, uses that pool.
- Library crates run on whatever pool their caller installed and build none of their own.
- An operation may use fewer workers than planned only under `ExecutionOrigin::Auto`, and only when a measurement
  justifies it.

## Run in parallel

Only this crate depends on Rayon. Other crates use `xrf_job::parallel`: its `prelude` with the parallel iterators,
`join`, `spawn`, `current_num_threads`, `current_thread_index` and the `ThreadPool` type. Pool building is not
re-exported: binaries build pools from an `ExecutionPlan`, and tests from `xrf_job::testing::create_test_pool(workers)`.

- `PoolOnceLock` is a value built once, which pool workers may wait on while its build fans out over Rayon. A plain
  `OnceLock` deadlocks there. Each build starts threads, so keep a plain `OnceLock` for a build that never reaches
  Rayon.
- `ReadAhead` caches values read once each by name, such as a model's shape from its file. `read_ahead(names)` starts
  reads on the pool given by `with_pool`, `find_or_read(name)` returns a value, and `read_all(names)` reads many at once
  and waits. Reads ahead change only how long a caller waits, so a deterministic replay stays the same as long as the
  read returns the same value for a name every time.

## Schedule threads

Each call acts on the calling thread, so a pool's threads make theirs in the start handler of
`ExecutionPlan::build_pool_with`.

- `CpuTopology::read` lists the machine's logical processors, and `get_fastest_cache_domain(enough)` picks the fastest
  ones under one last-level cache, for threads that share memory.
- `CpuSets::select_for_current_thread` asks for a placement, which the scheduler keeps where it can.
- `ThreadPriority::set_for_current_thread` sets `Normal` or `AboveNormal`. Raise only a thread a frame waits on: raised
  worker or loader pools compete with those threads.

All three work on Windows only. Elsewhere the topology is empty, only `CpuSets::ANYWHERE` is accepted, and setting a
priority returns `false`.

## Notice a stuck thread

A thread that works in turns, such as a frame loop, holds a `ThreadHeartbeat`. It calls `beat` at the start of each
turn, and `rest` before a wait that may take any time. Each costs one load and one store. A long wait deep inside a turn
goes in `ThreadHeartbeat::rest_during`.

```rust
use xrf_job::{ThreadHeartbeat, ThreadPulse};

let heartbeat: ThreadHeartbeat = ThreadHeartbeat::start("xrf-render");

heartbeat.beat();

// On the thread that watches the others:
let earlier: Vec<ThreadPulse> = ThreadHeartbeat::read_all();
let now: Vec<ThreadPulse> = ThreadHeartbeat::read_all();

assert!(now[0].is_same_turn(&earlier[0]), "no turn has ended in between");
```

The watch decides how long a turn may take. A pulse also holds the thread's `SystemThreadId`, by which the thread's dump
is asked for. It is 0 on Linux.

## Features

- `testing`: the `xrf_job::testing` pools. Enable it from a dev-dependency.
- `typescript-bindings`: Specta types for the snapshot, outcome, span and plan types. Durations are sent as whole
  milliseconds.

## Checks

Run `cargo test --locked -p xrf-job` from the repository root.
