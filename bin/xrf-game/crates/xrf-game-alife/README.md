# xrf-game-alife

A-Life decides which objects are online near the actor and which offline objects get their turn to update. It keeps the
rules of X-Ray's A-Life that affect play, but not its stalls and faults.

`Alife::step` keeps no state. Its `AlifeContext` provides:

- `AlifeSettings`: the `[alife]` settings, read once at game start and never written.
- `AlifeState`: the time to the next update, the schedule's position and the last update's reports. The game world owns
  and saves it.
- The object registry, the A-Life hooks, the current graph level, the actor's position and the event destination.

## Settings

`AlifeSettings::read` reads `[alife]` from `configs/alife.ltx`. X-Ray requires every key, so a missing or invalid key is
logged as an issue and takes Call of Pripyat's value:

| Key                            | Meaning                                                                            |
| ------------------------------ | ---------------------------------------------------------------------------------- |
| `switch_distance`              | Base switch distance, 150 m.                                                       |
| `switch_factor`                | 0.1, giving an online distance of 135 m and an offline distance of 165 m.          |
| `schedule_min`, `schedule_max` | The update interval, spaced as X-Ray's scheduler does (265 ms in Call of Pripyat). |
| `process_time`                 | Not read. X-Ray compares microseconds with seconds, so it never limits anything.   |

## What an entity decides

`AlifePart` is the `alife` part of an `entity` definition: when the entity is online (`AlifeSwitching`) and the rule
that updates it offline (`AlifeScheduleRule`). `AlifePart::fill` gives both to an object that is placed or made in play,
and a placement may choose another switching.

## Switching

Once per update, `AlifeSwitch::sweep` checks every object on the current level that nothing holds, in id order:

- An offline object within the online distance goes online; an online object beyond the offline distance goes offline.
  Between the two nothing changes, so objects at the edge do not flicker.
- Some objects only ever go online, wherever they are: dead creatures, empty ammo boxes and those of an entity whose
  `alife.switching` is `always_online`, which the X-Ray import sets for zones, smart terrains, level changers,
  breakables, climbables and smart covers. Others only go offline, and some never switch.
- Held objects follow their holder.
- A squad switches by its nearest member: online when any member is within the online distance, offline when all are
  beyond the offline distance. Its members switch with it and are never checked alone. Empty squads stay as they are.

Scripts can replace or wrap the `alife.can_switch_online` and `alife.can_switch_offline` guards. Each switch is an
event, sent after the update to `alife.on_switched` and then to the game, which keeps recent ones for the A-Life panel
and the bridge.

Going online only adds a row to the online table; other systems build what online objects need. This avoids X-Ray's
stall when many objects come online at once.

Not implemented yet: objects on other levels going offline on a level change.

## Schedule

Each update, `AlifeSchedule::update` updates a fixed number of offline objects across all levels: `objects_per_update`,
10 where the tree sets none, as in Call of Pripyat.

- An object whose entity has an `alife.schedule` can be scheduled: stalkers, monsters, smart terrains and squads.
- An object needs an update while it is offline and not a squad member: a creature when alive and under A-Life control,
  a smart terrain when under A-Life control, a squad always.
- The walk continues in id order from where the last one stopped, wraps at most once, and never takes an object twice in
  one update.

With many objects, each waits its turn, as in X-Ray. The walk runs on the loop thread without a wall-time budget.

Not implemented yet: any work during an update, such as graph movement or squad and smart terrain decisions.

## Update order

`Alife::step` sets up a new game's state on its first step, then runs once per update interval of game time: first the
switch sweeps the current level, then the schedule runs, in X-Ray's order. Off the graph, the switch rests and the
schedule still runs.

`AlifeState::get_status` copies counts, switch distances, the time to the next update and the last reports into an
`AlifeStatus` for the console, panels and the bridge. Its `describe_*` methods give every reader the same text. The last
reports are not saved, since no step reads them.

## Checks

Run `cargo test --locked -p xrf-game-alife` from the repository root.
