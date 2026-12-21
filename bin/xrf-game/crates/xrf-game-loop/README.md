# xrf-game-loop

The game loop: it steps the game state at a fixed rate on its own thread and publishes the data presentation reads. It
knows nothing about gameplay; [xrf-game-state](../xrf-game-state/README.md) composes the game's systems into one
`LoopState`, `GameState`, which the loop steps.

## Stepping

`LoopStepper` holds the state and its `LoopTime` (tick and step length). `step` applies the commands that arrived since
the last tick, in arrival order, then steps each system in `SYSTEMS` order and returns their events. It has no clock,
so the same commands always produce the same frames, which recordings rely on.

After every command and every system step, the stepper calls the state's `apply_deferred`, so lifecycle changes from
one system reach all systems before the next one runs.

- **`LoopState`** is the composition root. Its `Command` is any external change from the player, the console or an
  agent. It routes commands to systems, steps each system, emits events, publishes a frame, and lists its systems in
  step order. `get_span` names each system's timing span. The stepper opens a profiler zone of the same name around
  the system's step.
- **`LoopOutcome`** is what `apply` returns: `Taken`, or `Refused` with a one-line error and no state change. Refused
  commands still count as taken by their tick, so recordings keep them and replays reach the same refusal. Outcomes
  are never recorded.
- **`LoopSystem`** is one part of the state with its rules, such as movement or A-Life. It owns its state and reaches
  the rest only through the context the root hands it for each command and step (`()` when it needs none).
  Dependencies are typed parameters rather than lookups, so the borrow checker proves no two systems write the same
  data, and tests can build a context alone.
- **Faults:** a step fault is returned instead of continuing on half-applied state. The loop stops, logs the fault once
  and reports it in its status.
- **Game time** belongs to the state. The loop counts ticks and passes each step's length; the game advances its own
  time from them, never from the wall clock, so saves keep it and the game can set it.

## Thread

`GameLoop::start` runs a `LoopStepper` on a `LoopClock`. Tick `k` is due at `anchor + k × step`, 100 ticks per second by
default (X-Ray's physics rate). The thread sleeps until each tick, then takes waiting commands, steps, publishes the
frame and queues events. When more than 25 ticks behind, the clock drops the lost time instead of catching up.

A state that is not whole until its first step says so through `LoopState::has_begun`; the game's world fills in when
A-Life first updates it. `GameLoop::start` then returns only after the thread has stepped that first tick, and publishes
no frame before it, so no caller reads, holds or commands an unfinished state. A state still not begun after that tick
faults the loop, and a replay that takes a command or a load at that tick is refused, because no session could.

Named holds (`LoopPauseReason`) pause the loop. Holds are a set, so releasing twice does nothing and other holds stay.

| Call                  | Effect                                                                                               |
| --------------------- | ---------------------------------------------------------------------------------------------------- |
| `pause(reason)`       | Holds the loop before its next tick. Commands wait for the next tick taken.                          |
| `resume(reason)`      | Releases that hold. With no holds left, ticking resumes one tick from now; the held time is dropped. |
| `step(reason, ticks)` | Runs that many ticks despite all holds, then holds for `reason`. Releasing `reason` ends it early.   |
| `snapshot`            | Reads the state between ticks, held or not, for status, console reads, level changes and saves.      |
| `supply(command)`     | Hands a replay the command it waits for (see Recording and replay).                                  |
| `fault(error)`        | Stops the loop as faulted, for a replay whose awaited command cannot be supplied.                    |
| `subscribe(read)`     | Keeps a model of the state fresh until the returned handle drops (see Subscribed models).            |

Each call but `fault` replies on a channel once taken. `LoopSession::paused_by` starts the loop held at its first tick,
or at the tick after for a state that has not begun, so a replay can be stepped from the start. Dropping the loop stops and joins its thread.

## Recording and replay

A session's result depends only on its start state, each tick's commands and the loads put in place between ticks, so a
`LoopCommandLog` (every command with its tick, plus the end tick) is enough to reproduce a stretch of it. A load moves
the tick back, so a `LoopReplay` holds a session as parts: the first log, then each load (`LoopLoggedRestore`, the tick
it was saved at and what it makes of the state) with the log after it. `GameLoop::start` takes a `LoopSession`:

- **`replay`** steps a `LoopReplay` again. Until its end, each tick takes the logged commands and drops live ones, and
  where a part ends its load is put in place before the next tick's commands, as the recording took it; afterwards
  live commands play. A replay refuses a load of its own. `is_replaying` says whether a command sent now would be
  dropped, `is_replayed(tick)` whether a step was replayed, both set by the loop thread.
- **Awaited commands:** a command too large to keep in a log is logged by name (`push_awaited`). At the tick that takes
  it, the loop stops before the step, publishes the name (`LoopSnapshots::get_awaited`) and wakes its runner. While it
  waits, it still answers snapshots, pauses and a stop. Once `supply` hands the command over, it steps on from that
  tick, so the wait changes no tick. If the command cannot be supplied, `fault` ends the replay.
- **Sending:** live commands go through `GameLoop::send` or `send_answered` only. Both refuse at once with `LoopError`
  (`Replaying { end }` or `Stopped`). `send_answered` also receives a `LoopAnswer` with the taking tick and the
  outcome; `send`, used for player input, gets no answer. Every refusal is logged.
- **`observer`** is a `LoopObserver` called on the loop thread after each step, with the tick's commands, and after
  each load (`on_restore`), live or replayed. It observes without steering. The game writes its recorder and replay
  check as observers, since only it can serialise commands and saves and compare state.
- **`round_trip`** is a `LoopRoundTrip` called on the loop thread after each step, before the frame is published and
  the observer sees the state. It may take the state out and put what it makes of it back, as a save written and
  loaded again does, but is handed the tick and cannot move it. Its error faults the loop at that tick. The game's
  `--save-every` check is one.
- **`waker`** is woken after each frame, each snapshot reply, and on stop, so presentation can sleep between its own
  work.

`GameLoop::restore` answers once the loop took over from the load: its frame published and its observer told. A load
during a step ends the step, a replayed one included. Holds, steps and snapshots change no state and are not logged. A
command sent while held is logged at the tick that takes it, so paused and stepped sessions replay to the same result as
straight ones.

## Presentation data

- **Frames:** `LoopSnapshots` keeps the last two `LoopFrame`s. `read(now)` returns both with a blend factor one tick
  behind the latest, which presentation uses to interpolate (`LoopBlend`). Each frame counts the loads put in place
  (`restores`), so a frame across a load is told apart (`LoopRead::is_restored`) and nothing is drawn between.
- **Status:** the snapshots also carry `LoopStatus` (running, faulted, or stopped) and `LoopPace` (running, paused at a
  tick, or stepping to a tick). `LoopStatus::check` returns an error for a loop that no longer steps.
- **Events:** `LoopEvents` queues each step's events with their tick. Unlike frames, events are never dropped or
  merged.
- **Timings:** `get_timings` returns, per tick: the whole tick without sleep, the state step, each system's span,
  frame assembly and the subscribed models (`models`), each with its latest, mean and worst over the last second, plus
  how late ticks started. Only the loop thread reads the clock, and the state never reads times back, so timed and
  untimed runs match and nothing timed is recorded. `LoopTimingSums` does the window arithmetic and is public, so the
  main thread can reuse it.

## Subscribed models

A screen that shows rarely changing data subscribes to a model of it instead of rebuilding it from every frame.

- **`LoopModelRead<S>`** defines the read. `find_key(&S)` returns a cheap `Eq` key of the model's inputs, and
  `build(&S)` builds the model. Both take the state by shared reference, so a read cannot change it.
- **`GameLoop::subscribe(read)`** sends the read to the loop thread as a control, like `snapshot`. It returns a
  `LoopSubscription<M>`. Its `get_latest` returns an `Arc<LoopModel<M>>` with the model and the tick it was built at.
- **Rebuilds.** For each subscription the loop keeps the last key and the stepper's count of replaced states
  (`get_replacements`). Each load and each round trip replaces the state, and a replaced state carries no change
  stamps. The loop rebuilds a model only when the key or that count changed. It checks after each published frame,
  after each load, and once when the subscription arrives, so a held loop answers at once. The refresh is timed as the
  `models` span. Frames count only loads (`restores`), so a round trip is never drawn as a load.
- **Unsubscribing.** Drop the handle. The loop holds a `Weak` to the subscription and discards the read once the
  handle is gone. With nothing subscribed, no read runs, as in a headless run.
- Subscriptions change no state and reach neither the observer nor a recording.

## Checks

Run `cargo test --locked -p xrf-game-loop` from the repository root.
