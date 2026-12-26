# xrf-game-hooks

Typed hooks through which game systems call their own behaviour, so mod scripts can replace or wrap it. Rust provides
the default behaviour; scripts may override it. No script engine runs yet.

- **`Hook<H>`** is one hook, a typed field of a system's hooks struct (`WeaponHooks`, `HealthHooks` and so on, each in
  its system's crate). It holds its name in scripts, its `HookKind`, the function (`H`, a `dyn Fn`) and whether that is
  still the default. The game resolves every hook once at start, so a step calls the function directly, with no lookup
  by name. `replace` swaps the function and returns the old one, for wrapping.
- **`get_listing`** returns a `HookListing`: name, kind, and whether the default is still in place. Any replacement,
  even a wrapper, clears that flag for good. The console's `hooks` command lists them. A step reads the flag only to
  skip calling a default, so it is not part of the saved state.
- **Kinds:**
  - events: notified afterwards, in id order;
  - guards: called before an action, which they may refuse;
  - modifiers: may change a value;
  - condlist conditions and effects, named after X-Ray's script tables (`xr_conditions.<name>`, `xr_effects.<name>`).
- **`EventBuffer`** collects a system's events during a step. Afterwards the game drains it in id order, keeping each
  object's own order, first to the event hooks and then to presentation.

## Checks

Run `cargo test --locked -p xrf-game-hooks` from the repository root.
