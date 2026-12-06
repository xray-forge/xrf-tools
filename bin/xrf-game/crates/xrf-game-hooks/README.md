# xrf-game-hooks

Game hook points: systems call their own behaviour through one registry by name, so mod scripts can replace or wrap
it. Rust builds the core and Lua may override it; no script engine runs yet, but the registry is the API scripts will
use.

- `HookRegistry` holds every point by name. Systems declare each point (`HookPoint<H>`: name, `HookKind` and function
  type `H`) with a Rust default at game start (`register`), and read the entry each time they act (`get`).
  `replace` swaps an entry by name and returns the old one for wrapping; functions of the wrong type are refused.
  Runtime-named points such as condlist functions use `register_named` and `find`.
- `list` returns every point in name order as `HookListing`s: name, kind, and whether it still holds its default
  (replacement, even by a wrapper, clears this for good). The game console's `hooks` command reads it. The flag never
  steers a step, so it stays out of the state digest.
- Kinds: events (notified afterwards in id order), guards (may refuse), modifiers (may change a value), and condlist
  conditions and effects named after X-Ray's script tables (`xr_conditions.<name>`, `xr_effects.<name>`).
- `EventBuffer` holds a system's events (`ObjectEvent`) during a step. The game state drains it afterwards in id order,
  keeping each object's order, first to event hooks, then to the loop's presentation queue.
- Declared points so far: A-Life's switch (`alife.can_switch_online`, `alife.can_switch_offline`,
  `alife.on_switched`, in `xrf-game-alife`'s `AlifeHooks`) and trader character picks
  (`simulation.choose_character`, in `xrf-game-simulation`'s `CharacterHooks`).

## Checks

Run `cargo test --locked -p xrf-game-hooks` from the repository root.
