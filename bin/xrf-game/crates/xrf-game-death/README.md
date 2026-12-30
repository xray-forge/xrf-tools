# xrf-game-death

Loot of dead stalkers, and the release of their bodies. The rules follow xrf-engine's
`DropManager` (over `managers\drop_manager.ltx` and its includes) and `ReleaseBodyManager` (over
`managers\release_body_manager.ltx`), written in Rust behind hooks instead of script.

## Loot

`DeathLootConfig::read` reads the kept items (`[keep_items]`), the ammo sections (`[ammo_sections]`) and the items a
held weapon allows to drop (`[item_dependence]`). It skips the counts (`[item_count_<n>]`), which only
`import-xray-definitions` reads. Every other section of numbers is a community's drops or a level's multipliers. A level
without its own section uses `[default]`, and an item missing from the level's section counts 0. A tree without the file
leaves inventories alone and drops nothing.

How many of an item drop is a definition, `loot_counts`:

```ltx
[loot_counts.default]
counts.medkit.min = 1
counts.ammo_9x18_fmj = { min = 10, max = 30 }

[loot_counts.master]
counts.medkit = { min = 0, max = 1 }
```

The one named `default` counts what the others leave out, so a table lists only the items it counts otherwise, and
`min = 0` alone stops an item from dropping. An item that neither counts never drops. The caller names the table, and
one that nothing declares counts as the default does. The game takes the one that its difficulties name, and reports a
tree that names drops without a default table.

Two files hold a `[keep_items]` section, and it means a different thing in each:

| File                 | Read              | Means                                                        |
| -------------------- | ----------------- | ------------------------------------------------------------ |
| `drop_manager.ltx`   | its item sections | never released or worn; a body carrying one is never released |
| a body's custom data | only its presence | the body's whole inventory stays as it was                   |

The caller passes the body's custom data as `DeathLootScene::custom_data`, and `DeathLoot::plan` looks there for both
markers, `[keep_items]` and `[dont_spawn_loot]`.

`DeathLoot::plan` decides a body's loot before anything changes:

1. **Carried items**, in a bag or not, are kept or released by the type in their definition (`ItemType`):
   - kept: bolts, `[keep_items]` items, artefacts, weapons, detectors, outfits, helmets and eatables;
   - released: everything else, including ammo, binoculars and items without a definition.

   Every kept weapon except grenades wears down to 40–80% condition. `[keep_items]` in the body's custom data keeps the
   whole inventory.

2. **Community drops:** each item whose required weapon the body still holds draws a count between the bounds times
   the level's multiplier. Ammo makes all its rounds on a single chance; other items roll a chance each.
   `[dont_spawn_loot]` in the custom data drops nothing.

Draws come from a stream the caller passes in, in held-item and key order, so a death's loot is stable for a seed.
Scripts can change the result through the `death.loot` modifier hook, which receives the plan before it applies.

The caller applies the plan: it releases items, sets conditions, and creates the new items, boxing ammo by its item's
`box_size`.

Not modelled: the `dont_spawn_loot` line of a logic section, and the marking of items a dying stalker drops.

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
