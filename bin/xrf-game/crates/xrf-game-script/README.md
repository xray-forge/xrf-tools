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
- **Runs** (`game_object_api_run.rs`) take the API by value and end its yield: `guard_hits`, `tell_movement`, `fire_all`
  and `update_binders`. A script holds the API by reference, so it cannot start one.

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
