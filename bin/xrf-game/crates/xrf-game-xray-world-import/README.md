# xrf-game-xray-world-import

Reads X-Ray's world files into the game's own model. The model takes its shape from what the game needs, never from
these files, so a reader of another format can stand in for this crate without a change to the game.

`XrayWorldImport::read_spawn` takes the bytes of a spawn file and returns a `GameSpawn`: its identity, placed objects,
world graph and patrol paths.

- **Placements:** every object that reads is a placement keyed by its level and name. The file's order is not kept. Its
  story id comes from the `[story_object]` section of its own custom data, and its holder's spawn id becomes the
  holder's key. Its entity is its section, spelt as a definition's name. Neither spawn ids nor the file's numeric story
  ids leave this crate. Two objects sharing a key or a story id refuse the file, and objects that do not read are logged
  and left out. What every object has (entity, name, position, facing, graph vertex, switching and custom data) is a
  field of the placement.
- **Parts:** what only some objects have goes into `PlacementParts` by placement key: volumes, ladders, visuals, and
  what boxes, creatures and traders start with. Only this crate knows which X-Ray class has which, and no packet leaves
  it. A hanging lamp that X-Ray does not spawn with its R2 renderer gets no visual.
- **Switching:** a placement chooses one only where the packet's flags keep the object from going online or offline.
  Otherwise its entity definition decides.
- **Items:** an item's part (`ItemPart`) tells how it differs from a new one, and its definition gives the rest. This
  crate reads no definitions, so every item's visual and every ammo box's rounds are parts, even when its definition
  says the same.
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
