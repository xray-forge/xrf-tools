# xrf-game-loop

The game loop: the game's state stepped at a fixed rate on a thread of its own, and what presentation reads of it. It
knows no gameplay: the game puts its systems together into one `LoopState`, and the loop steps that.

## The step

`LoopStepper` holds the state and its `LoopTime` (the tick and the step). `step` gives the state the commands that
arrived since the last tick, in the order they arrived, then steps it from the tick's time, answering the events the
step told. It has no clock of its own: the same commands step the same state to the same frames, which a recorded
session checks (`src/tests/loop_stepper.rs`).

- `LoopState` is the composition root: the whole state as the game puts its systems together, whose `Command` is every
  change from outside (the player, the console, an agent). It routes each command to its system, steps its systems in
  its order, tells its `Event`s, publishes a `Frame` presentation reads, and names the spans of its step it times
  (`SPANS`, [what presentation reads](#what-presentation-reads)). `apply` answers a `LoopOutcome`: `Taken`, or
  `Refused` with the state's `Refusal`, a reason said to a person in one line, the state left as it was. A system's
  `apply` answers its own (`LoopSystem::Refusal`, `Infallible` for one that takes every command), which the root says
  as its own (`LoopOutcome::map_refusal`). A refused command is taken by its tick all the same: a recording keeps it
  and a replay reaches the same refusal from the same state, so the outcome is never recorded.
- `LoopSystem` is one part of the state and its rules (movement, A-Life). It owns its state and reaches nothing else by
  itself: what it needs of the rest (the registry's tables, another system's values, where it tells its events, the
  hook registry) is its `Context`, which the root hands it each step (`()` for none). Dependencies are injected as typed
  parameters, never looked up from a container, so they show in the signature and the borrow checker proves two
  systems never write the same data; a system is tested by building its context alone (`src/tests/test_state.rs`).
- A step answers a fault rather than logging it and stepping on half applied: the loop then stops, logs the fault once
  and says so in its status.
- Game time is the game's state, not the loop's: the loop counts ticks and hands each step its length, and the game
  moves its own time by them, never by the wall clock, so a save keeps it and the game may set it.

## The thread

`GameLoop::start` steps a `LoopStepper` by a `LoopClock`: tick `k` stands at `anchor + k × step`, 100 ticks a second
by default (X-Ray's physics step). It sleeps to each tick's instant with `thread::sleep` rather than a timed receive,
whose wait on Windows is coarser, takes the commands waiting, steps, publishes the frame and queues the step's events.
Behind its clock by more than 25 ticks, the clock gives that time up rather than stepping through it at once.

The loop is held still by named holds (`LoopPauseReason`, which the game names): `pause(reason)` holds it before its
next tick (commands wait for the next tick it takes), `resume(reason)` lets that hold go, and once none stands it ticks
again a tick after now, the time held given up. A set, not a count: a hold let go twice lets go nothing more, and
another's hold stands. `step(reason, ticks)` ticks that many ticks at the loop's rate under every hold, counted from
the tick that takes it, then holds for `reason`; letting that reason go ends the step. Each answers on a channel once
taken (the pace, or `LoopStepTaken`), the pace published first. `LoopSession::paused_by` starts the loop held at its
first tick, so a replay can be stepped through. `snapshot` reads the state between two ticks, held or not, its answer
on a channel of its own:
a query, as the control endpoint's status, a console read, a level change or a save reads it. The session's waker is
woken once each answer is sent, so its reader takes it without waiting for a frame (a paused loop publishes none); a
stopped loop drops the read, and its channel says no answer will come. Dropping the loop stops its thread and waits
for it.

## Recording and replaying

A session's outcome depends on the state it started from and the commands each tick took, and on nothing else, so a
session is kept as a `LoopCommandLog`: each command with the tick that took it, in order, and the tick the session
ended at. `GameLoop::start` takes a `LoopSession`, which by default is live and unwatched:

- `replay`, a log to step again. Until its end each tick takes the log's commands for it and live commands are let
  go; from its end the loop takes live commands, so a replay is played on from where it stopped. `get_replay_end`
  says where that is, and `is_replaying` whether a command sent now is let go. Every live command goes through
  `GameLoop::send` or `send_answered`, which answer at once why it is not taken (`LoopRefusal`: `Replaying { end }` or
  `Stopped`), so no sender decides that itself; there is no raw sender to go round it. The channel carries each
  command with an optional reply: `send_answered` gets one, and the tick that takes the command answers on it after
  its step (`LoopAnswer`: that tick and the state's `LoopOutcome`), or drops it once the loop stopped first, so its
  receiver says no answer comes; `send`, the player's, carries none and makes no channel. Each refusal is logged at
  the tick, heard or not. A replay's commands come from its log and answer nobody.
- `witness`, a `LoopWitness` called on the loop's thread: the commands each tick is about to take, then the stepper
  as the step left it. It reads and never steers. A recorder is one, and so is a replay's check; the game writes both,
  since only it can serialize its commands and compare its state.
- `waker`, a standard `Waker` the loop's thread wakes as it publishes each tick's frame, the step's events queued
  before it, as it answers a snapshot, and as it stops, so whoever presents the loop rests between its own work
  rather than looking for them.

Holds, steps and snapshots move no state, so none is logged: a command sent while held is logged at the tick that
takes it, and a session paused and stepped replays to the same values as one ticked straight.

## What presentation reads

- `LoopFeed` keeps the last two published `LoopFrame`s, shared (`Arc`) rather than copied, so a frame holds tables of
  any size: the tick and the state's own frame. A frame is stamped with its tick's instant, not with when it was
  stepped. `read(now)` answers both frames and how far between them `now` stands, one tick behind the latest
  (`LoopRead`), and presentation blends what it draws of them (`LoopBlend` for a value); the lock is held only to clone
  two handles. The feed also carries `LoopStatus`: running, faulted (the tick and the fault, a panic among them) or
  stopped; and `LoopPace`: running, paused at a tick with the holds standing, or stepping to a tick. Nobody keeps a
  copy of the pace; `is_paused` says whether what is drawn is the latest tick's, carried nowhere.
- `LoopEvents` queues what the steps told, each `LoopEvent` stamped with its tick, in order, never dropped or merged
  however rarely presentation takes them, unlike the frames, which it samples.
- The feed also carries `LoopTimings`, what the ticks cost (`get_timings`), published every tick beside the pace and
  never in a frame: the whole tick (the sleep left out), the state's step, each span the state names, and the frame's
  assembly, each a `LoopTiming` with its latest time and its mean and worst over the last window of a second's ticks
  (whole windows one after another, not a sliding one); how late each tick's work began after its due instant; and
  how many ticks of the window began more than a tick late. The state names its spans (`LoopState::SPANS`, each a
  `LoopSpan` at its own index) so the loop knows none of its systems, and times each through the `LoopSpans` its
  step is handed (`spans.time(span)`, timed until dropped), which only the loop's thread fills from the clock:
  `LoopStepper::step` times nothing and reads no clock, `step_timed` times into the times it is given. The state
  never reads a time back, so a state stepped timed comes to the state stepped untimed, and nothing timed is
  recorded or digested. A tick reads the clock eleven times beyond its sleep (its start, the step's two ends, two for
  each span, the frame's two ends) and copies a few spans under the feed's lock, allocating nothing. The window's
  arithmetic is `LoopTimingSums` (each time written as its timing's latest and summed; a window's end, whenever its
  owner ends it, makes each mean and worst), public so the game's main thread keeps its own times the same way over
  windows it ends by the clock.

## Checks

Run `cargo test --locked -p xrf-game-loop` from the repository root.
