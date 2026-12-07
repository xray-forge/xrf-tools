# xrf-game-loop

The game loop: the game state stepped at a fixed rate on its own thread, and the data presentation reads from it. It
knows no gameplay; the game composes its systems into one `LoopState`, which the loop steps.

## Step

`LoopStepper` holds the state and its `LoopTime` (tick and step length). `step` applies the commands that arrived since
the last tick, in arrival order, then steps each of the state's `SYSTEMS` in order and returns their events. After
every command and every system step it calls the state's `apply_deferred`, so what one deferred reaches every system
before the next runs (`src/tests/loop_deferred.rs`). It has no clock, so the same commands always produce the same
frames, which recorded sessions check (`src/tests/loop_stepper.rs`).

- `LoopState` is the composition root. Its `Command` is any external change from the player, console or an agent. It
  routes commands to systems, steps the `System` the loop names (`step_system`), hands on what each deferred, emits
  `Event`s, publishes a `Frame`, and lists its `SYSTEMS` with their timed spans ([presentation data](#presentation-data)).
- `apply` returns a `LoopOutcome`: `Taken`, or `Refused` with a one-line `Error` and no state change. Systems return
  their own `LoopSystem::Error` (`Infallible` when they take everything), which the root maps
  (`LoopOutcome::map_error`). Refused commands still count as taken by the tick, so recordings keep them and replays
  reach the same refusal; outcomes are never recorded.
- `LoopSystem` is one part of the state with its rules, such as movement or A-Life. It owns its state and reaches the
  rest only through its `CommandContext` and `Context`, handed in by the root with each command and each step (`()`
  when it needs none), and
  takes what the root hands on as its `Deferred` (`apply_deferred`). Dependencies are typed parameters rather than
  container lookups, so the borrow checker proves no two systems write the same data, and tests build a context alone
  (`src/tests/test_state.rs`).
- A step fault is returned rather than stepping on half-applied state; the loop stops, logs it once and reports it in
  its status.
- Game time belongs to the game state: the loop counts ticks and passes each step's length, and the game advances its
  own time from them, never from the wall clock, so saves keep it and the game can set it.

## Thread

`GameLoop::start` steps a `LoopStepper` on a `LoopClock`: tick `k` is due at `anchor + k × step`, 100 ticks per second
by default (X-Ray's physics step). It sleeps until each tick with `thread::sleep`, which is finer on Windows than a
timed receive, then takes waiting commands, steps, publishes the frame and queues events. More than 25 ticks behind,
the clock drops the lost time instead of catching up.

Named holds (`LoopPauseReason`) pause the loop:

- `pause(reason)` holds it before its next tick; commands wait for the next tick taken.
- `resume(reason)` releases that hold. With no holds left, ticking resumes one tick from now and the held time is
  dropped. Holds are a set, so double releases do nothing and others' holds remain.
- `step(reason, ticks)` runs that many ticks at the loop's rate under all holds, then holds for `reason`; releasing
  `reason` ends the step early.
- Each replies on a channel once taken (the pace, or `LoopStepTaken`), after the pace is published.
- `LoopSession::paused_by` starts the loop held at its first tick, so replays can be stepped from the start.
- `snapshot` reads the state between ticks, held or not, replying on its own channel, for status queries, console
  reads, level changes and saves. The session waker is woken after each reply, so readers need not wait for a frame;
  a stopped loop drops the read and its channel reports no answer.

Dropping the loop stops and joins its thread.

## Recording and replay

A session's outcome depends only on its start state and each tick's commands, so it is stored as a `LoopCommandLog`:
every command with its tick, in order, plus the end tick. `GameLoop::start` takes a `LoopSession`, live and unwatched
by default:

- `replay` steps a log again: until its end each tick takes the logged commands and drops live ones; afterwards live
  commands play on. `get_replay_end` returns the end and `is_replaying` whether a command sent now would be dropped.
- Live commands go only through `GameLoop::send` or `send_answered`, which refuse at once with `LoopError`
  (`Replaying { end }` or `Stopped`); there is no raw sender.
- `send_answered` attaches a reply channel: after the taking tick's step it receives a `LoopAnswer` with that tick and
  the `LoopOutcome`, or nothing if the loop stops first. `send`, used for player input, carries no channel. Every
  refusal is logged at its tick, and replayed commands reply to nobody.
- `observer` is a `LoopObserver` called on the loop thread with each tick's commands and the stepper after the step. It
  observes without steering; recorders and replay checks are observers, written by the game since only it can
  serialize commands and compare state.
- `waker` is a standard `Waker` woken after each frame (with its events queued first), each snapshot reply, and on stop,
  so presentation can rest between its own work.

Holds, steps and snapshots change no state and are not logged; a command sent while held is logged at the tick that
takes it, so paused and stepped sessions replay to the same values as straight ones.

## Presentation data

- `LoopSnapshots` keeps the last two `LoopFrame`s, shared via `Arc` so frames can hold large tables. Frames carry their
  tick's due instant. `read(now)` returns both frames and the blend factor one tick behind the latest (`LoopRead`);
  presentation interpolates values with `LoopBlend`. The lock only clones two handles.
- The snapshots also carry `LoopStatus` (running, faulted with tick and fault, or stopped) and `LoopPace` (running,
  paused at a tick with its holds, or stepping to a tick). `is_paused` says whether the latest tick is drawn without
  interpolation.
- `LoopEvents` queues step events as tick-stamped `LoopEvent`s, never dropped or merged, unlike sampled frames.
- `get_timings` returns `LoopTimings`, published every tick beside the pace, never in frames: whole tick without
  sleep, state step, each named span and frame assembly, each a `LoopTiming` with its latest time and its mean and
  worst over the last one-second window; tick lateness; and the window's count of ticks late by more than a tick.
- The state names each system's span in `LoopState::SYSTEMS`, and the stepper times each system at
  its place in that list through `LoopSpans` (`spans.time(place)` until dropped). Only the loop thread reads the clock: `LoopStepper::step`
  times nothing, and `step_timed` writes into given slots. The state never reads times back, so timed and untimed steps match and
  nothing timed is recorded or digested. A tick reads the clock eleven times besides sleeping and allocates nothing.
- `LoopTimingSums` does the window arithmetic and is public, so the game's main thread aggregates its own times the
  same way over clock-based windows.

## Checks

Run `cargo test --locked -p xrf-game-loop` from the repository root.
