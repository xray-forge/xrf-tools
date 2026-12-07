# xrf-game-alife

A-Life: which objects are online near the actor, and which offline objects get their turn to update. The rules keep
no state of their own: `Alife` is a unit struct whose `Alife::step` reads and writes only what its `AlifeContext`
lends it:

- `AlifeConfig`, kept by the game in its static data and never written by a step: the `AlifeSettings` read from the
  configs, and read-only `AlifeData` (the game graph and patrols from `xrf-game-graph`, simulation configs from
  `xrf-game-simulation`), read once at start and shared.
- `AlifeState`, owned and saved by the game world: the time to the next update, the schedule's position and the last
  update's reports. `AlifeState::forget` takes the world's object lifecycle and forgets nothing, as A-Life keeps no row
  per object.
- The object registry (`xrf-game-objects`), its hooks (`AlifeHooks`, on `xrf-game-hooks`), the current graph level,
  the actor's position and the event destination, so a new level is swept from the next step.

The game owns the draw seed.

It matches what players see of X-Ray's A-Life rather than its code: rules that shape play are kept, stalls and faults
are not. Each part is its own module, measured and replaceable alone.

## Settings

`AlifeSettings::read` reads `[alife]` (`gamedata/configs/alife.ltx`) through `xrf-game-config`. X-Ray reads every key
unconditionally, so missing or invalid keys are issues and take Call of Pripyat's values:

- `switch_distance` 150 m and `switch_factor` 0.1 give the online distance (135 m) and offline distance (165 m).
- `schedule_min` and `schedule_max` give the update interval as X-Ray's scheduler spaces it (`CSheduler::ProcessStep`):
  265 ms in Call of Pripyat.
- `process_time` is not read: X-Ray compares its microseconds with seconds, so it never limits anything.

## Switch

`AlifeSwitch::sweep` (`CALifeSwitchManager`) weighs every unheld object on the current level once per update, in id
order:

- Offline objects within the online distance go online, and online objects beyond the offline distance go offline;
  between the two nothing changes, so objects at the edge do not flap.
- Objects that may only go online do so anywhere: restrictors (zones, smart terrains, level changers), breakables,
  climables, smart covers, dead creatures and empty ammo boxes. Objects that may only go offline do so, and objects
  that may do neither stay (`switch_object`).
- Held objects follow their holder (`ObjectRegistry::bring_online`, `take_offline`).
- Squads go by their nearest member: online when any member is within the online distance, offline when all are
  beyond the offline distance, members with them. Members are never weighed alone, and empty squads stay
  (`CSE_ALifeOnlineOfflineGroup`).

Guards are `AlifeHooks`' typed hooks: `alife.can_switch_online` (defaulting to `ObjectSwitching`) and
`alife.can_switch_offline` (`ObjectSwitching` and `ObjectRegistry::may_go_offline`), which a script can replace or
wrap. Each switch is an `AlifeEvent` held in an `EventBuffer` and sent after the update's writes, in id order,
to `alife.on_switched` (no-op by default) and then to the game. The game keeps recent events with their ticks for
presentation only (the A-Life panel's Events, the bridge's `events` read, `alife_events`).

Unlike X-Ray, which builds the whole client object on the main thread when switching online (`Process_spawn`) and
stalls when many arrive, going online here is only an online table row; other systems build what online objects need.

Not yet implemented: objects on other levels going offline on a level change.

## Schedule

`AlifeSchedule::update` (`CALifeScheduleRegistry`) updates a fixed number of offline objects across all levels per
update (`objects_per_update`: 10 in Call of Pripyat, 20 in Anomaly):

- Updatable objects have a schedule row set by class (`ObjectScheduleKind`): stalkers and monsters, smart terrains
  (and Clear Sky factions), and squads.
- An object needs an update while offline and not a squad member: creatures when directly controlled and alive, smart
  terrains when directly controlled, squads always (`ObjectRegistry::needs_update`, X-Ray's `need_update`).
- The walk runs in id order from the last stop, wraps at most once, never takes an object twice per update, and stamps
  each taken object with the tick.

With many objects each waits its turn, so offline squads move at X-Ray's cadence. Unlike X-Ray, which keeps a separate
due list that drifts from the objects and runs it on its own thread, the due state is read from the tables during the
walk on the loop thread, with no wall-time budget.

Not yet implemented: any work on an update, such as graph movement or squad and smart terrain decisions.

## Update

`Alife::step` updates a new game's `AlifeState` on its first step, then once per update interval of simulated time:
the switch sweeps the current level, then the schedule runs, as `CALifeUpdateManager::update` orders them. Off the
graph, the switch rests and the schedule still runs.

`AlifeState::get_status` copies counts, the config's switch distances, time to the next update, and the last sweep and
schedule reports with their ticks into an `AlifeStatus` in constant time, for the console, developer panels and
control endpoint to read between ticks. It formats itself (`describe_state`, `describe_update`, the reports'
`describe`), so every reader shows the same text. `AlifeState`'s digest covers the time to the next update and the
schedule's position; reports are never read back by a step, so it skips them, and the config is not state at all.

## Checks

Run `cargo test --locked -p xrf-game-alife` from the repository root.
