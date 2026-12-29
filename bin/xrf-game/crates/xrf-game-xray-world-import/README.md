# xrf-game-xray-world-import

Reads X-Ray's world files into the game's own model. The model takes its shape from what the game needs, never from
these files, so a reader of another format can stand in for this crate without a change to the game.

`XrayWorldImport::read_spawn` takes the bytes of a spawn file and returns a `GameSpawn`: its identity, world graph and
patrol paths. The objects it places are not read here:
[xrf-game-xray-definition-import](../xrf-game-xray-definition-import/README.md) writes them as definitions once.

- **Graph:** vertices keep the file's order, so a vertex's id is its index in the file. The file's level numbers are
  replaced by the graph's own `LevelId`s. The cross tables, which map level nodes to vertices, are not kept, since
  offline objects do not need them. `WorldGraphBuilder` checks the rest.
- **Patrols:** a point on no graph vertex says so with `None`, where the file holds the largest number. `GamePatrols`
  checks the rest.
- **Ground:** the AI map nodes the file names under objects, vertices and points are not kept. The level finds the
  ground by position, which the file's own numbers often miss by a floor or by hundreds of metres.

`XrayWorldImport::read_ai_map` takes the bytes of a level's AI map and returns a `WalkableHeightfield`, which
`xrf-navigation-mesh` builds the level's navigation mesh from. Only the ground's height and the links between nodes are
kept, not cover and light. A map with a link to a node that is not beside its own is refused.

A file whose graph or patrols fail these checks is refused with an error naming what failed.

## Checks

Run `cargo test --locked -p xrf-game-xray-world-import` from the repository root.
