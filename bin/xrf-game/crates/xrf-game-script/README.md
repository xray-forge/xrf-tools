# xrf-game-script

What scripts keep per object in the game world, as X-Ray keeps a script's per-object state: data only, no system and
no script runtime. Game crates under `bin/xrf-game` may depend on it beside `xrf-game-objects` and `xrf-game-world`.

- **Stores** (`ScriptStores`): per object, its binder, its named values and the callback kinds set on it. Every row
  is saved and digested; rows outlive going offline, as a server object keeps its script data, and end with the
  object.
- **Binders** (`ScriptBinder`): the class a script bound to an object (`object_binder`) and the bytes its `save` wrote
  at the last real save. A digest reads the bytes as they stand and never calls `save`.
- **Named values** (`NamedStore`, `ScriptValue`): values mods keep on an object by name: bool, number, string, object
  id, vector, or a table ordered by key, so saves and digests read them in one order.
- **Callback kinds** (`CallbackKind`, `CallbackSet`): `GameObject::ECallbackType` in monolith's order with every
  optional kind its build enables (58), each found by its `callback` table name; a set holds one bit per kind. The
  functions live outside the state, and a load sets them again from the binder.
