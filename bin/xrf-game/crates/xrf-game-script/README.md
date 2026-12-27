# xrf-game-script

The simulation's side of scripts: the API a script sees, the hooks it can define, and the script data kept for each
object. No script runtime exists yet: Rust closures in a `ScriptModule` stand in for script functions.

Everything here runs in the tick, and what it changes is saved and replayed. Nothing here may serve a screen.

## Running scripts

- **`ScriptContext`** is all of the game a script can reach: the registry, the facts, the random streams, the script
  data, requests to creatures, the list of the killed, and the item definitions. The game state lends these for one
  yield, so the crate never names the state or its stores.
- **`GameObjectApi`** is built from a context and handed to each script function (`&mut GameObjectApi`). Its methods are
  grouped by domain, `game_object_api_<domain>.rs`. A setter writes at once, so a script reads its own writes. A created
  item exists at once and is filled and brought online when the yield ends (`close`).
- **Runs** (`game_object_api_run.rs`, and `LogicStep` for rules) take the API by value and end its yield: `guard_hits`,
  `tell_movement`, `fire_all` and `update_binders`. A script holds the API by reference, so it cannot start one.

## Functions

Scripts and definitions call a native function by name. It is called on one object, its subject, or on none when it is
about the world, as `set_fact` is. A function is a struct of its parameters deriving `Definition`, so their types,
bounds and help are declared once, as a definition's fields are. It implements one trait, which decides what it may do:

- **`GameCondition`** answers yes or no from a `GameQueryContext`, a read-only part of the game, and never draws.
- **`GameValueQuery`** answers a value from the same, or nothing when the subject has none.
- **`GameAction`** changes the game, and answers whether the subject could take the change.

`GameFunctions::list` names them all, and the game's description lists them from it with `API_VERSION`. To add one,
write its file under `src/function/`, implement a trait with its `Subject`, and add it to the list. Native code calls
the same struct (`SetHealthAction { health: 0.5 }.run(api, id)`), so no function has a second implementation. Bounds are
checked where a call is read from text, not in a native call.

A condition written as text ([xrf-game-expression](../xrf-game-expression/README.md)) calls them through
`GameExpressionFunctions`, which reads the arguments into the function's struct once, with the bounds and references of
a definition's fields. `GameQueryContext` then answers each evaluation. A condition cannot call an action, or a query
whose value it cannot compare (`GameFunctionValue`): a text, which it could not check, or a position.

A definition calls an action as a record, `{ action = set_health, entity = guide, health = 0.5 }`, read into a
`GameActionCall`. The word of `action` picks the fields beside it: the parameters the action declares and, unless it is
about the world, the `entity` it is asked of. An action may refuse its own parameters by what the game declares
(`GameAction::find_problem`), as `set_fact` refuses a value its fact does not take.

## Rules

A rule runs actions when something happens (`src/logic/`). It is a definition:

```ltx
[rule.robbery_repaid]
if = robbed and is_alive(guide)
once = true
do.1 = { action = set_fact, fact = robbed, value = false }
do.2 = { action = set_health, entity = guide, health = 1 }

[rule.medic_lost]
when.event = death
if = item_count(subject, medkit) > 0
do.1 = { action = set_fact, fact = medic_died }
```

- **What wakes it.** Without `when`, a change of any fact its `if` reads, and once when the game first has the rule.
  Else `when.event`, or `when.every`, in seconds of play, first after that time.
- **Its events** are those script callbacks hear (`src/event/`): `hit`, `death`, `weapon_fired` and `weapon_jammed`.
  Callbacks run right after the weapons and the health of the tick, rules later in it. A rule runs once for each event.
- **Whom an event concerns.** Its `if` and its actions name them by role: `subject` in every event, `killer` in
  `death`, `attacker` in `hit`, as in `if = subject == guide and killer == actor`. A rule that names a role its event
  does not have is refused (`ScriptEventKind::get_roles`).
- **`LogicStep`** runs once a tick. It fixes the woken rules first, then runs them one by one in name order, each judged
  on what those before it left. Two rules that wait for one fact, and each clear it, therefore give one reward.
- **A fact a rule sets** wakes rules on the next tick, never in the same one.
- **`RuleStates`** is saved: the rules the game has met, and those with `once` that have run. A load runs nothing again.
- **`RuleTrace`** keeps the latest firings for tools, outside saves and digests: what woke the rule, each term of its
  condition, and whether each action was done.

## Hooks

`ScriptHooks::resolve` binds a module's functions to typed fields once at game start and refuses an unknown name, a
wrong shape (`ScriptFunction`) or an unknown callback kind. It holds the before-hit guards, the actor's jump and landing
listeners, the global callbacks and the binder classes. The systems' own hooks stay in their crates, and
`ResolvedHooks` in [xrf-game-state](../xrf-game-state/README.md) joins both.

`ScriptCallbacks` holds the functions scripts set on single objects. They are not saved, so a load clears them.

## Saved data

- **`ScriptStores`** holds, per object, its binder, its named values and the callback kinds set on it. Every row is
  saved. Rows survive the object going offline, as a server object keeps its script data, and end with the object.
- **`ScriptBinder`** is the class a script bound to an object (`object_binder`) and the bytes its `save` wrote at the
  last save. A replay digest reads those bytes and never calls `save`.
- **`NamedStore`** holds values mods keep on an object by name (`ScriptValue`): bool, number, string, object id, vector,
  or a table ordered by key, so saves always read them in one order.
- **`CallbackKind`** lists X-Ray's `GameObject::ECallbackType` in its order, including every optional kind the engine's
  build enables (58 in all), each found by its `callback` table name. A `CallbackSet` holds one bit per kind. A save
  keeps only the kinds, not the callback functions.

## Checks

Run `cargo test --locked -p xrf-game-script -p xrf-game-state` from the repository root. The state's
`src/tests/game_scripts.rs` runs guards, listeners, callbacks and binders in a whole game.
