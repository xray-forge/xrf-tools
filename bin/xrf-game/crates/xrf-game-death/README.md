# xrf-game-death

What death leaves: the loot a dead stalker keeps and when its body is released. The rules follow xrf-engine's
`DropManager` over the tree's `managers\drop_manager.ltx` (and the files it includes) and `ReleaseBodyManager` over
`managers\release_body_manager.ltx`, as Rust behind hooks rather than script.

- `DeathLootConfig::read` reads the kept items (`[keep_items]`), the ammo sections (`[ammo_sections]`), the items a held
  weapon lets drop (`[item_dependence]`), and the count bounds of each difficulty (`item_count_<n>`). Every other
  section of numbers is a community's drops or a level's multipliers, by the name it is asked under; a level naming none
  takes `[default]`'s, and an item its level leaves out counts 0. A tree without the file keeps every inventory as it
  was and drops nothing.
- `DeathLoot::plan` decides a body's `DeathLootPlan` from a `DeathLootScene` before anything changes:
  - each held item is kept or released by kind, from its class rather than xrf-engine's section lists: binoculars go
    though their class is a weapon's; a bolt, a kept item, an artefact, a weapon, a detector, an outfit, a helmet and
    an eatable stay; anything else goes, ammo included. Every weapon that stays but an RGD-5 or F-1 wears to 40-80%
    condition, a kept one too, as `isWeapon && !isGrenade` decides. `[keep_items]` in the body's custom data keeps the
    whole inventory;
  - then the body's community drops: each item whose dependency the body still holds draws a count between its level's
    bounds (LuaJIT's `floor(d * (max - min + 1)) + min`, ceiled), then ammo makes all its rounds on one chance and
    other items each on a chance of their own. `[dont_spawn_loot]` in the custom data drops nothing.
- Draws come from the stream the caller hands in, in held-item and key order, so a death's loot is stable per seed;
  `DropManager` follows Lua's table order, which no run repeats.
- `DeathHooks.loot` (`death.loot`, a modifier) is handed the plan before it applies and returns the loot the body gets.

Not modelled: a logic section's `dont_spawn_loot` line (no scripts run) and the dropped mark on items a dying stalker
lets fall (none falls yet). The caller applies a plan: it releases the items, sets the conditions and makes the items,
ammo boxed by its section's `box_size`.

## Body release

- `BodyReleaseConfig::read` reads `[config]`: `min_distance` (70 m), `idle_after_death` (60,000 ms) and
  `max_body_count` (15), a missing or mistyped key keeping xrf-engine's default.
- `Corpses` holds the bodies waiting, each with the tick it died at, in death order; the caller saves and digests it,
  where xrf-engine keeps ids alone and loses the death time.
- `BodyRelease::can_release` lets a body go with no story id and no `[keep_items]` item held; info portions are not
  modelled. `DeathHooks.can_release` (`death.can_release`, a guard) may refuse any body on top.
- `BodyRelease::pick` forgets bodies no longer creatures, then for each corpse over the cap takes the farthest that is
  dead, lay `idle_after_death` and stands beyond `min_distance` of the player, the first of equals in death order, and
  stops when none may go. The caller releases what it picks.

## Checks

Run `cargo test --locked -p xrf-game-death` from the repository root.
