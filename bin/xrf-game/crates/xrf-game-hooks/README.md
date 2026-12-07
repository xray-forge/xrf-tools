# xrf-game-hooks

Game hooks: systems call their own behaviour through typed hooks, so mod scripts can replace or wrap it. Rust builds the
core and scripts may override it; no script engine runs yet.

- `Hook<H>` is one hook as a typed field of a system's hooks (`WeaponHooks`, `HealthHooks` and the others, each in its
  system's crate): the name scripts know it by, its `HookKind`, the function it holds (`H`, a `dyn Fn`) and whether that
  is still the system's default. The game resolves every hook once at its start, so a step calls the function it holds
  with no lookup by name and no type check. `replace` swaps the function and returns the old one for wrapping.
- `get_listing` gives a `HookListing`: name, kind, and whether the hook still holds its default (replacement, even by a
  wrapper, clears this for good). The game console's `hooks` command lists them. The flag never steers a step, so it
  stays out of the state digest.
- Kinds: events (notified afterwards in id order), guards (may refuse), modifiers (may change a value), and condlist
  conditions and effects named after X-Ray's script tables (`xr_conditions.<name>`, `xr_effects.<name>`).
- `EventBuffer` holds a system's events (`ObjectEvent`) during a step. The game state drains it afterwards in id order,
  keeping each object's order, first to event hooks, then to the loop's presentation queue.

## Checks

Run `cargo test --locked -p xrf-game-hooks` from the repository root.
