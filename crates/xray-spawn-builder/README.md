# xray-spawn-builder

Builds a game spawn from every level's `level.ai`, `level.spawn` and `level.game`, with the same result as SDK 0.7's
`xrAI -s`: one file with the game graph, cross tables, entities, artefact points and patrols.

## Build a spawn

```rust,no_run
use std::path::PathBuf;

use xrf_job::JobHandle;
use xrf_ltx::LtxStandardDialect;
use xray_spawn_builder::{GameSpawnGamedata, GameSpawnOptions, GameSpawnRequest};

fn main() -> xrf_error::XrfResult {
  let request = GameSpawnRequest {
    gamedata: PathBuf::from("gamedata"),
    levels_root: None,
    levels: None,
    destination: None,
    name: String::from("all"),
    options: GameSpawnOptions::default(),
    is_forced: false,
  };
  // A mod built on DLTX patch files is read under `xrf_dltx::DltxDialect`, which the binaries pick.
  let outcome = GameSpawnGamedata::build(&request, &LtxStandardDialect, &JobHandle::inert())?;

  println!("{}: {} objects on {} levels", outcome.path, outcome.objects, outcome.levels.len());

  Ok(())
}
```

- `GameSpawnGamedata::build` reads a gamedata root and writes the spawn to disk. `build_into` passes it to a
  `SpawnFileWriter` instead.
- `GameSpawnSources::build` builds the same spawn from levels in memory (`SpawnLevelSource`), such as those of an
  archive.
- `GameSpawnGamedata::list_levels` lists the levels of `game_levels.ltx` and marks those with a complete directory.

Classes of sections come from the root's `configs/system.ltx`, read under the dialect the caller picks, or else from
`xray-spawn`'s built-in table (`SpawnSectionClasses`). When the configs cannot be read, the table is used alone and the
report says why.

Levels are read in parallel, which does not change the result. The job reports three stages under
`GameSpawnGamedata::PROGRESS_STAGES` (levels read, spawn built, spawn written), and a cancelled build stops between
them.

## Refusals and the report

A case xrAI asserts on is an error that names the level and the entity:

- a spawn name that is not a plain file name, or an unforced build over an existing spawn;
- no level requested, a level requested twice or missing from the list, or no listed level complete;
- an object section without a class;
- a level without entities, or with none of its graph points kept;
- no actor, or more than one;
- two entities with one story id, or two patrols with one name;
- a level changer that leads to a level not built, or to a graph point its level lacks;
- a start level not built.

A case xrAI tolerates is a warning in the report:

| Check                | Finding                                                                 |
| -------------------- | ----------------------------------------------------------------------- |
| `spawn.configs`      | Configs that could not be read, so classes come from the built-in table |
| `spawn.graph-points` | A graph point left out of a level's graph, and the reason               |
| `spawn.connections`  | A connection to a level outside the build, left out                     |
| `spawn.separators`   | A restrictor whose border cuts AI map nodes off                         |

With `is_separator_strict`, a separator cut is an error too. To check one level's AI map and objects without a build,
call `SpawnSeparatorCheck::new(&map).find_cuts(level, objects)`; `SpawnSeparatorCut::describe` returns a cut's message.

## Build steps

| Directory     | Contents                                                                     |
| ------------- | ---------------------------------------------------------------------------- |
| `gamedata/`   | Build over a gamedata root: level list, level files, request and outcome     |
| `map/`        | AI map of a level (`SpawnAiMap`), its path search and cross table            |
| `graph/`      | Graph points and game graph of a level                                       |
| `merge/`      | Merge of the levels' graphs, and GSC's random stream (`SpawnRandom`)         |
| `entity/`     | Placement of a level's entities, artefact points and patrols; level changers |
| `separator/`  | Check for space restrictors that cut an AI map apart                         |
| `game_spawn/` | Build from levels already read, the actor's start and the report             |
| `output/`     | `SpawnFileWriter` and the disk writer                                        |
| `verify/`     | Comparison of two spawns                                                     |

Each level goes through steps 1 to 4, and the build then joins the levels:

1. **AI map.** `SpawnAiMap::find_node` finds a position's node as the engine's `CLevelGraph` does: the nearest node of
   its cell at or below it, or else the nearest above it.
2. **Graph points.** Each graph point of `level.spawn` becomes a game vertex on the node under it. A point within about
   3 cm of a kept one, over no node, or on a kept point's node is left out (`SpawnGraphPointRemoval`).
3. **Cross table.** Each node belongs to the graph point the fewest links away, the earlier of equals. Unreached nodes
   keep the first vertex.
4. **Level graph.** Vertices whose regions touch are joined. An edge weighs the flat distance when a straight walk joins
   its points, otherwise the length of xrAI's A\* path smoothed by straight walks. The path decides the weight, so the
   search follows xrAI's rules, ties included. The longest edge of each triangle is then dropped in both directions.
5. **Merge.** Levels go in id order, placed in the shared world by their offsets. Each vertex keeps a tenth of its
   region's nodes as level points, at most 255, or all of ten or fewer. They are drawn from GSC's random stream, which
   xrAI never seeds, so they equal the shipped ones. A graph point's connection becomes an edge weighed by the distance
   in the shared world.
6. **Entities.** An object that uses the AI map takes the node under it and moves onto it when outside its cell; any
   other takes the level's first vertex. Anomalous zones draw their artefact points from the same random stream. Ways of
   `level.game` become patrols.
7. **Links.** Each level changer takes the vertex of the graph point it names. When the requested start level is not the
   actor's own, the actor moves to the first vertex of that level that a search of the game graph reaches.
8. **Deterministic output.** Patrols are sorted by name, a patrol point over no node takes the nearest node's vertex,
   and both GUIDs derive from the content. xrAI's output depends on string addresses, uninitialised memory and random
   GUIDs.

## Comparison with the shipped spawn

For the five levels of vanilla Call of Pripyat:

- The cross tables equal the shipped ones bit for bit.
- All edges match in target and order. Of 2,550 weights, 2,548 match to a few millionths; the other two take another
  path, about half a metre different.
- The merged graph chunk of 27 MB differs only in its GUIDs and in 121 bytes of those weights.
- All 6,464 entities match in order, node, vertex, distance, position and links, as do all 39,584 artefact points and
  every patrol point over a node.

The remaining differences are what xrAI leaves to chance: GUIDs, patrol order, the 282 patrol points over no node, and
uninitialised update fields.

`GameSpawnVerifier::verify` compares two spawns by these rules and returns a `GameSpawnDifference` for each part that
differs, with the count and the first item. It also ignores the order of entities, numbers within 0.001 and edge weights
within 1%.

## Checks

Run `cargo test --locked -p xray-spawn-builder` from the repository root. The tests build small synthetic levels and
need no game files. They use the `new_mock` constructors behind `xray-spawn`'s `mocks` feature.
