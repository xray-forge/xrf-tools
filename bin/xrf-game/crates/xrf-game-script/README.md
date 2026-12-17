# xrf-game-script

What scripts keep per object in the game world, as X-Ray keeps a script's per-object state. The crate holds data only,
with no system and no script runtime. Game crates may depend on it alongside `xrf-game-objects` and `xrf-game-world`.

- **`ScriptStores`** holds, per object, its binder, its named values and the callback kinds set on it. Every row is
  saved. Rows survive the object going offline, as a server object keeps its script data, and end with the object.
- **`ScriptBinder`** is the class a script bound to an object (`object_binder`) and the bytes its `save` wrote at the
  last real save. A replay digest reads those bytes as they are and never calls `save`.
- **`NamedStore`** holds values mods keep on an object by name (`ScriptValue`): bool, number, string, object id, vector,
  or a table ordered by key, so saves always read them in one order.
- **`CallbackKind`** lists X-Ray's `GameObject::ECallbackType` in monolith's order, including every optional kind its
  build enables (58 in all), each found by its `callback` table name. A `CallbackSet` holds one bit per kind. The
  callback functions live outside the saved state, and a save keeps only the kinds: a load clears the functions.

## Checks

Run `cargo test --locked -p xrf-game-script` from the repository root.
