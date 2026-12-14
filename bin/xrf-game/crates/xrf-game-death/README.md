# xrf-game-death

What death leaves behind: the loot a dead stalker keeps, and when its body is released. The rules follow xrf-engine's
`DropManager` (over `managers\drop_manager.ltx` and its includes) and `ReleaseBodyManager` (over
`managers\release_body_manager.ltx`), written in Rust behind hooks instead of script.

## Loot

`DeathLootConfig::read` reads the kept items (`[keep_items]`), the ammo sections (`[ammo_sections]`), the items a held
weapon allows to drop (`[item_dependence]`), and the item count bounds per difficulty (`item_count_<n>`). Every other
section of numbers is a community's drops or a level's multipliers. A level without its own section uses `[default]`,
and an item missing from the level's section counts 0. A tree without the file leaves inventories alone and drops
nothing.

Two files hold a `[keep_items]` section, and it means a different thing in each:

| File                 | Read              | Means                                                        |
| -------------------- | ----------------- | ------------------------------------------------------------ |
| `drop_manager.ltx`   | its item sections | never released or worn; a body holding one is never released |
| a body's custom data | only its presence | the body's whole inventory stays as it was                   |

The caller passes the body's custom data as `DeathLootScene::custom_data`, and `DeathLoot::plan` looks there for both
markers, `[keep_items]` and `[dont_spawn_loot]`.

`DeathLoot::plan` decides a body's loot before anything changes:

1. **Held items** are kept or released by class:
   - kept: bolts, `[keep_items]` items, artefacts, weapons, detectors, outfits, helmets and eatables;
   - released: everything else, including ammo and binoculars.

   Every kept weapon except the RGD-5 and F-1 grenades wears down to 40–80% condition. `[keep_items]` in the body's
   custom data keeps the whole inventory.

2. **Community drops:** each item whose required weapon the body still holds draws a count between the level's
   bounds. Ammo makes all its rounds on a single chance; other items roll a chance each. `[dont_spawn_loot]` in the
   custom data drops nothing.

Draws come from a stream the caller passes in, in held-item and key order, so a death's loot is stable for a seed.
Scripts can change the result through the `death.loot` modifier hook, which receives the plan before it applies.

The caller applies the plan: it releases items, sets conditions, and creates the new items, boxing ammo by its section's
`box_size`.

Not modelled: a logic section's `dont_spawn_loot` line (no scripts run yet) and marking items a dying stalker drops
(nothing drops yet).

## Body release

- `BodyReleaseConfig::read` reads `[config]`: `min_distance` (70 m), `idle_after_death` (60,000 ms) and
  `max_body_count` (15). A missing or invalid key keeps xrf-engine's default.
- `Corpses` lists the bodies waiting for release with the tick each died, in death order. The game saves it; xrf-engine
  keeps only ids and loses the time of death.
- `BodyRelease::can_release` allows a body with no story id and no `[keep_items]` item. The `death.can_release` guard
  hook can refuse any body. Info portions are not modelled.
- `BodyRelease::pick` drops entries that are no longer creatures, then, while there are more corpses than the cap, picks
  the farthest one that has been dead for `idle_after_death` and lies beyond `min_distance` from the player. It stops
  when none qualifies. The caller releases what it picks.

## Checks

Run `cargo test --locked -p xrf-game-death` from the repository root.
