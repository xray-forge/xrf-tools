# xrf-job

Progress reporting, cooperative cancellation and worker limits for long-running XRF operations, and how the operating
system schedules a thread: where it runs and its priority.

An operation takes a `JobHandle` (usually in its options struct) and runs on an installed thread pool. The CLI and the
editor decide where progress goes, when to cancel, and how many workers to use.

Live messages belong to [xrf-output](../xrf-output/README.md), and final findings to
[xrf-report](../xrf-report/README.md).

## Report progress

A `JobHandle` is one run's progress and cancellation. Clones share the run: the editor gives one clone to the thread
doing the work and keeps another to call `cancel` on.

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

### Scopes

- `enter(id, total)` pushes a scope and returns a `JobScope`, which leaves the scope when dropped. Pass `None` for an
  unknown total.
- `enter_bytes` enters a scope counting bytes (`ProgressUnit::Bytes`).
- A scope counts with `advance` or `advance_by(units)`, nests with its own `enter`, and reads its count with
  `get_completed`.
- Scopes are `Send` and `Sync`, so a pool's workers can all advance one scope.
- `set_detail` names what a sequential job is working on; leave it empty for parallel work.

### Snapshots

Each `JobProgress` snapshot carries the whole active stack (outermost first), the `duration` since the handle was
created, and the current `detail`.

- Each scope counts what its owner advances: checks for a parent, units for a leaf. Leaving a child adds nothing to its
  parent.
- The stack shows nesting, not siblings. Work running beside other work in one job uses `without_progress`: a handle
  sharing the job's cancellation and clock whose scopes reach no sink.
- Entering and leaving a scope report at once. `advance` reports only when the interval has passed, from whichever
  worker gets there first, so a sink is called from any thread and blocking in it blocks that worker.
- `report_if_due` lets a phase with nothing to count still report; `get_progress` reads the current snapshot.

### Spans

A span is a named, timed part of a job's work, measured on the job's clock. `in_span(name, work)` runs `work` inside a
profiler zone on the current thread, then records a `JobSpan` with its `start` and `duration`. Use one span per phase a
report names, never one per unit.

- A handle, its clones and its `without_progress` handles share one record and may write to it from any thread. Work
  that runs in parallel records overlapping spans.
- `recording_spans` returns a handle of the same run (progress, cancellation, clock) with a separate record, so a step's
  report holds only its own spans. `take_spans` returns them in start order, an outer span before the ones inside it,
  and empties the record.
- Scopes are not timed. A `JobScope` may be left on another thread, where a profiler zone cannot end, and its id names a
  progress bar, not a phase.

### Sinks

- `NoopSink` discards snapshots.
- `RecordingSink` keeps every snapshot for tests (`list_reported`, `take_reported`).
- Consumers write their own: the CLI's `TerminalProgressSink` writes a line to stderr every two seconds when stderr is
  a terminal (otherwise the CLI's handle is inert); the editor forwards snapshots to the window.

## Cancel

Cancellation is cooperative; nothing is interrupted or rolled back.

- `cancel` sets a flag.
- `is_cancelled` reads it, before expensive work.
- `check_cancelled` returns `XrfError::Cancelled`, so a loop or a parallel `try_for_each` stops with `?`.

The operation catches its own `Cancelled` and returns its normal result with `outcome` set to `JobOutcome::Cancelled`,
so the caller still learns which files were written. That result's counts describe the work done before the stop, not
a finished total.

## Limit workers

`ExecutionRequest` is what a caller asked for, parsed from text:

- `auto` (any case);
- a worker count from 1 to `ExecutionRequest::MAX_WORKERS` (1024);
- a share of the host, from `1%` to `100%`.

Anything else is `XrfError::Invalid`, naming the accepted forms.

`resolve` turns it into an `ExecutionPlan` for this host. `auto` uses `std::thread::available_parallelism`; a share
rounds down, to at least one worker. `get_origin` says whether the count was `ExecutionOrigin::Auto` or `Requested`.

```rust
use std::str::FromStr;

use xrf_job::{ExecutionOrigin, ExecutionPlan, ExecutionRequest};

# fn main() -> xrf_error::XrfResult {
// What a command line said, parsed without asking the machine anything.
let requested: ExecutionRequest = ExecutionRequest::from_str("50%")?;

// What it means on this host.
let plan: ExecutionPlan = requested.resolve();

assert!(plan.get_workers().get() >= 1);
assert_eq!(plan.get_origin(), ExecutionOrigin::Requested);
# Ok(())
# }
```

The plan's worker count is a ceiling for the whole operation.

- A binary runs one operation in `plan.install(..)`, or keeps one pool from `plan.build_pool()` and installs every
  operation into it. Nested Rayon work, including a dependency's, inherits that pool.
- Library crates call `par_iter` on whatever pool their caller installed and build none of their own.
- An operation may use fewer workers than planned only under `ExecutionOrigin::Auto`, and only when a measurement
  justifies it. A `Requested` count was chosen by a person.

## Run in parallel

Rayon is this crate's dependency alone. Other crates fan out through `xrf_job::parallel`: its `prelude` (`par_iter`
and the other parallel iterators), `join`, `spawn`, `current_num_threads`, `current_thread_index` and the
`ThreadPool` type, all running on the pool installed around the caller. Pool building is not re-exported: binaries
build theirs from an `ExecutionPlan`, and tests from `xrf_job::testing::create_test_pool(workers)` (feature
`testing`), whose threads are named `TEST_WORKER_NAME`.

### `PoolOnceLock`

`PoolOnceLock` is a value built once, which pool workers may wait on while its build fans out over Rayon.

A plain `OnceLock` deadlocks there. The worker building it takes other jobs while waiting in its own `join`, and one of
those jobs waits on the lock being filled. `PoolOnceLock::get_or_init` runs the build on a separate pool while the
caller's worker sleeps.

- The separate pool is as wide as the caller's, so a large build uses the cores of the waiting workers. While the
  caller's other workers stay busy, the process briefly runs more threads than its plan.
- `single_threaded` builds on one thread, for a small value built often.
- Called outside any pool, the build runs on one thread.

Use a plain `OnceLock` for a value whose build never reaches Rayon, since each `PoolOnceLock` build starts its pool's
threads. Inside a build, a plain `OnceLock` whose own build fans out over Rayon deadlocks on that pool too.

### `ReadAhead`

`ReadAhead<V>` keeps values read once each by name through one shared read, such as a model's shape read from its file.
`read_ahead(names)` starts the reads on a pool given by `with_pool` and returns at once, their answers waiting until
needed; `find_or_read(name)` gives the kept value, else a read ahead's that ended, else reads it now on the calling
thread, dropping a read ahead still running. A value, and what the cache counts, never depends on when or whether its
read ahead ran, only how long the caller waits, so a deterministic loop may read ahead without parting from a replay, as
long as the read gives the same value for a name every time. `read_all(names)` reads many at once on the installed pool
and waits, for what a run needs first.

## Schedule threads

This crate owns how the operating system schedules a thread. Each call acts on the calling thread, so a pool's threads
take theirs in its start handler (`ExecutionPlan::build_pool_with`); each answers whether the system took it.

- `CpuTopology::read` lists the machine's logical processors (`LogicalProcessor`: CPU set id, efficiency class,
  last-level cache and its size). `get_fastest_cache_domain(enough)` picks the fastest class's processors under one
  last-level cache, for threads sharing memory, or none where that keeps nothing apart or holds fewer than `enough` and
  half the machine.
- `CpuSets` names the processors a thread asks to run on, a soft placement the scheduler keeps where it can;
  `CpuSets::ANYWHERE` names none. `select_for_current_thread` applies it.
- `ThreadPriority::set_for_current_thread` ranks the thread `Normal` or `AboveNormal` against every ready thread on the
  machine. Only a thread a frame waits on is raised: it then keeps running while background work of any process takes
  every core. A raised process or loader pool competes with those threads instead.

All three act on Windows (`GetSystemCpuSetInformation`, `SetThreadSelectedCpuSets`, `SetThreadPriority`). Elsewhere
the topology is empty, only `ANYWHERE` is taken, and priority answers `false`.

## Features

- `testing`: `xrf_job::testing`, the pools tests build. Enable it from a dev-dependency.
- `typescript-bindings`: Specta types for the snapshot, outcome and plan types. `JobProgress` sends `duration` as whole
  milliseconds.

## Checks

Run `cargo test --locked -p xrf-job` from the repository root.

Sources: the [handle](src/job/job_handle.rs), [scope](src/job/job_scope.rs) and
[execution plan](src/execution/execution_plan.rs). They are grouped into `job/`, `progress/` and `execution/`; every
type is exported from the crate root, and the `parallel` and `testing` modules carry the Rayon surface.
